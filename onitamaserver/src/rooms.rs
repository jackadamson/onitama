use std::collections::HashMap;
use std::time::{Duration, Instant};

use actix::{Actor, ActorContext, Addr, AsyncContext, Context, Handler, StreamHandler};
use actix_web_actors::ws;
use rand::prelude::*;
use serde_cbor::ser;
use tokio::task::JoinHandle;
use tokio::time;

use onitamalib::{GameMessage, GameState, Move, Player};

use crate::messages::{
    AddressedGameMessage, CloseRoom, CreateRoom, Evict, JoinRoom, JoinedRoom, LeftRoom,
    SocketGameMessage,
};

/// Socket
///
pub struct RoomWs {
    room: Option<Addr<OnitamaRoom>>,
    server: Addr<OnitamaServer>,
    room_key: Option<String>,
    id: String,
    token: Option<String>,
    last_heartbeat: Instant,
}

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(20);

impl RoomWs {
    pub fn new(
        server: Addr<OnitamaServer>,
        room_key: Option<String>,
        id: String,
        token: Option<String>,
    ) -> RoomWs {
        RoomWs {
            room: None,
            server,
            room_key,
            id,
            token,
            last_heartbeat: Instant::now(),
        }
    }
}

impl Actor for RoomWs {
    type Context = ws::WebsocketContext<Self>;
    fn started(&mut self, ctx: &mut Self::Context) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            if act.last_heartbeat.elapsed() > HEARTBEAT_TIMEOUT {
                info!("Dropping unresponsive connection: {}", act.id);
                ctx.stop();
            } else {
                ctx.ping(b"");
            }
        });
        let addr = ctx.address();
        let token = self.token.clone();
        match self.room_key.clone() {
            None => {
                let msg = CreateRoom { addr, token };
                self.server.do_send(msg);
            }
            Some(room_key) => {
                let msg = JoinRoom {
                    addr,
                    room_key,
                    token,
                };
                self.server.do_send(msg);
            }
        }
    }

    fn stopped(&mut self, ctx: &mut Self::Context) {
        if let Some(room) = &self.room {
            room.do_send(LeftRoom(ctx.address()));
        }
    }
}

impl Handler<Evict> for RoomWs {
    type Result = ();
    fn handle(&mut self, _msg: Evict, ctx: &mut Self::Context) {
        self.room = None;
        ctx.close(Some(ws::CloseCode::Normal.into()));
        ctx.stop();
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for RoomWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        self.last_heartbeat = Instant::now();
        let data = match msg {
            Ok(ws::Message::Ping(msg)) => {
                ctx.pong(&msg);
                return;
            }
            Ok(ws::Message::Binary(data)) => data,
            Ok(ws::Message::Close(reason)) => {
                info!("Connection closed, reason: {:?}", reason);
                if let Some(room) = &self.room {
                    room.do_send(LeftRoom(ctx.address()));
                }
                return;
            }
            Ok(ws::Message::Text(_)) => {
                ctx.text("pong");
                return;
            }
            _ => {
                // Logging this occasionally produces terrabytes of logs
                // warn!("Received unexpected msg: {:?}", msg);
                return;
            }
        };
        let msg: GameMessage = match serde_cbor::from_slice(data.as_ref()) {
            Ok(msg) => msg,
            Err(err) => {
                warn!("Error deserializing player message: {:?}", err);
                return;
            }
        };
        let room = match &self.room {
            Some(room) => room,
            None => {
                warn!("Message sent too early");
                ctx.text("Error: Message too early");
                return;
            }
        };
        let msg = AddressedGameMessage {
            sender: ctx.address(),
            msg,
        };
        room.do_send(msg);
    }
}

impl Handler<JoinedRoom> for RoomWs {
    type Result = ();
    fn handle(&mut self, msg: JoinedRoom, ctx: &mut Self::Context) {
        let msg = match msg {
            JoinedRoom::Error { message } => GameMessage::Error { message },
            JoinedRoom::Success {
                addr,
                room_key,
                player,
                state,
                waiting,
            } => {
                info!("Joined room {} as {:?}: {}", room_key, player, self.id);
                self.room = Some(addr);
                self.room_key = Some(room_key.clone());
                GameMessage::Initialize {
                    state,
                    room_id: room_key.to_string(),
                    player,
                    waiting,
                }
            }
        };
        let msg = ser::to_vec(&msg).expect("failed to serialize initialize message");
        ctx.binary(msg);
    }
}

impl Handler<SocketGameMessage> for RoomWs {
    type Result = ();
    fn handle(&mut self, msg: SocketGameMessage, ctx: &mut Self::Context) {
        let SocketGameMessage(msg) = msg;
        let data = ser::to_vec(&msg).expect("Failed to serialize message");
        ctx.binary(data);
    }
}

/// Room
///
pub struct OnitamaRoom {
    game_state: GameState,
    red: Option<Addr<RoomWs>>,
    blue: Option<Addr<RoomWs>>,
    key: String,
    requested_rematch: Option<Player>,
    red_token: Option<String>,
    blue_token: Option<String>,
    close_room_handle: Option<JoinHandle<()>>,
}

impl OnitamaRoom {
    pub fn new(key: String) -> OnitamaRoom {
        OnitamaRoom {
            game_state: GameState::new(),
            red: None,
            blue: None,
            key,
            red_token: None,
            blue_token: None,
            requested_rematch: None,
            close_room_handle: None,
        }
    }
}

impl Actor for OnitamaRoom {
    type Context = Context<Self>;
}

impl OnitamaRoom {
    fn send_to_player(&self, player: Player, msg: GameMessage) {
        let msg = SocketGameMessage(msg);
        let sock = match player {
            Player::Red => &self.red,
            Player::Blue => &self.blue,
        };
        match sock {
            None => {}
            Some(sock) => {
                sock.do_send(msg);
            }
        };
    }
    fn player_from_token(&self, token: &str) -> Option<Player> {
        if self.red_token.as_deref() == Some(token) {
            return Some(Player::Red);
        }
        if self.blue_token.as_deref() == Some(token) {
            return Some(Player::Blue);
        }
        None
    }
    fn seat_never_filled(&self, player: Player) -> bool {
        match player {
            Player::Red => self.red.is_none() && self.red_token.is_none(),
            Player::Blue => self.blue.is_none() && self.blue_token.is_none(),
        }
    }
    fn seat(&mut self, player: Player, socket: Addr<RoomWs>, token: Option<String>) {
        let (slot, slot_token) = match player {
            Player::Red => (&mut self.red, &mut self.red_token),
            Player::Blue => (&mut self.blue, &mut self.blue_token),
        };
        if let Some(old) = slot.replace(socket) {
            old.do_send(Evict);
        }
        *slot_token = token;
    }
    fn player_from_addr(&self, addr: &Addr<RoomWs>) -> Option<Player> {
        if Some(addr) == self.red.as_ref() {
            return Some(Player::Red);
        }
        if Some(addr) == self.blue.as_ref() {
            return Some(Player::Blue);
        }
        return None;
    }
    fn broadcast(&self, msg: GameMessage) {
        if let Some(sock) = &self.blue {
            let msg = SocketGameMessage(msg.clone());
            sock.do_send(msg);
        }
        if let Some(sock) = &self.red {
            let msg = SocketGameMessage(msg.clone());
            sock.do_send(msg);
        }
    }
}

impl Handler<JoinRoom> for OnitamaRoom {
    type Result = ();
    fn handle(&mut self, msg: JoinRoom, ctx: &mut Self::Context) {
        let socket = msg.addr;
        let token = msg.token;
        let reclaimed = token
            .as_deref()
            .and_then(|token| self.player_from_token(token));
        let mut waiting = false;
        let player: Player = match reclaimed {
            Some(player) => {
                waiting = self.seat_never_filled(player.invert());
                player
            }
            None => match (&self.red, &self.blue) {
                (None, None) => {
                    waiting = true;
                    let mut rng = thread_rng();
                    match rng.gen() {
                        true => Player::Red,
                        false => Player::Blue,
                    }
                }
                (Some(_), None) => Player::Blue,
                (None, Some(_)) => Player::Red,
                (Some(_), Some(_)) => {
                    let message = "Room is full".to_string();
                    let msg = JoinedRoom::Error { message };
                    socket.do_send(msg);
                    return;
                }
            },
        };
        match &self.close_room_handle {
            None => {}
            Some(handle) => {
                info!("Canceled room close: {}", self.key);
                handle.abort();
                self.close_room_handle = None;
            }
        };
        self.seat(player, socket.clone(), token);
        let addr = ctx.address();
        let room_key = self.key.clone();
        let msg = JoinedRoom::Success {
            addr,
            room_key,
            player,
            waiting,
            state: self.game_state,
        };
        socket.do_send(msg);
        // Send join message
        self.send_to_player(player.invert(), GameMessage::Joined);
    }
}

async fn delay_exit(addr: Addr<OnitamaRoom>) {
    time::sleep(time::Duration::from_secs(15)).await;
    addr.do_send(CloseRoom {});
}

impl Handler<LeftRoom> for OnitamaRoom {
    type Result = ();
    fn handle(&mut self, msg: LeftRoom, ctx: &mut Self::Context) {
        info!("Player left room: {}", self.key);
        let LeftRoom(addr) = msg;
        if self.player_from_addr(&addr).is_none() {
            return;
        }
        if self.blue.as_ref() == Some(&addr) {
            self.blue = None;
        }
        if self.red.as_ref() == Some(&addr) {
            self.red = None;
        }
        match (&self.blue, &self.red) {
            (None, None) => {
                info!("Room Empty: {}", self.key.clone());
                let addr = ctx.address();
                let handle = tokio::spawn(delay_exit(addr));
                self.close_room_handle = Some(handle);
            }
            _ => {
                self.broadcast(GameMessage::Disconnected);
            }
        };
    }
}

impl Handler<CloseRoom> for OnitamaRoom {
    type Result = ();
    fn handle(&mut self, _msg: CloseRoom, ctx: &mut Self::Context) {
        match (&self.blue, &self.red) {
            (None, None) => {
                info!("Room Closing: {}", self.key.clone());
                ctx.stop();
            }
            _ => {
                error!("Almost closed running room ({}), this is a bug", self.key);
            }
        };
    }
}

impl OnitamaRoom {
    fn handle_move(&mut self, game_move: Move, player: Player) {
        let board = match self.game_state {
            GameState::Playing { board } => board,
            GameState::Finished { .. } => {
                info!("Attempted move on finished game");
                return;
            }
        };
        if board.turn != player {
            error!("Not player's turn");
            return;
        }
        let new_state = match board.try_move(game_move) {
            Ok(new_state) => new_state,
            Err(err) => {
                error!("Player played illegal move: {:?}", err);
                return;
            }
        };
        self.game_state = new_state;
        let next_player = player.invert();
        let msg = GameMessage::Move { game_move };
        self.send_to_player(next_player, msg);
    }
    fn handle_rematch_request(&mut self, player: Player) {
        let requested_player = match self.requested_rematch {
            None => {
                self.requested_rematch = Some(player);
                let msg = GameMessage::RequestRematch;
                let other_player = player.invert();
                self.send_to_player(other_player, msg);
                return;
            }
            Some(requested_player) => requested_player,
        };
        if requested_player == player {
            info!("Player requsted rematch multiple times");
        } else {
            self.requested_rematch = None;
            let state = GameState::new();
            self.game_state = state;
            self.send_to_player(
                Player::Red,
                GameMessage::Initialize {
                    state,
                    room_id: self.key.to_string(),
                    player: Player::Red,
                    waiting: false,
                },
            );
            self.send_to_player(
                Player::Blue,
                GameMessage::Initialize {
                    state,
                    room_id: self.key.to_string(),
                    player: Player::Blue,
                    waiting: false,
                },
            );
        }
    }
}

impl Handler<AddressedGameMessage> for OnitamaRoom {
    type Result = ();
    fn handle(&mut self, msg: AddressedGameMessage, _ctx: &mut Self::Context) {
        let AddressedGameMessage { sender, msg } = msg;
        let player = match self.player_from_addr(&sender) {
            Some(player) => player,
            None => {
                error!("Received game message from socket that's not in game");
                let msg = GameMessage::Error {
                    message: "Player not in game".to_string(),
                };
                sender.do_send(SocketGameMessage(msg));
                return;
            }
        };
        match msg {
            GameMessage::Move { game_move } => {
                self.handle_move(game_move, player);
            }
            GameMessage::RequestRematch => {
                self.handle_rematch_request(player);
            }
            GameMessage::Error { message } => {
                error!("Received error from client: {}", message);
                return;
            }
            msg => {
                info!("Unexpected msg: {:?}", msg);
                return;
            }
        };
    }
}

/// Server
///
pub struct OnitamaServer {
    rooms: HashMap<String, Addr<OnitamaRoom>>,
}

impl OnitamaServer {
    pub fn new() -> OnitamaServer {
        OnitamaServer {
            rooms: HashMap::new(),
        }
    }
}

impl Actor for OnitamaServer {
    type Context = Context<Self>;
}

impl OnitamaServer {
    fn new_room_code(&mut self) -> Option<String> {
        self.rooms.retain(|_, room| room.connected());
        let mut rng = thread_rng();
        (0..200)
            .map(|_| format!("{:04}", rng.gen_range(0..10000)))
            .find(|code| !self.rooms.contains_key(code))
    }
}

impl Handler<JoinRoom> for OnitamaServer {
    type Result = ();
    fn handle(&mut self, msg: JoinRoom, _: &mut Self::Context) {
        let room_key = msg.room_key.clone();
        let addr = msg.addr.clone();
        let room = match self.rooms.get(&room_key) {
            None => {
                warn!("Player attempted to join non-existent room: {}", &room_key);
                let err_resp = GameMessage::Error {
                    message: "Requested room doesn't exist".to_string(),
                };
                addr.do_send(SocketGameMessage(err_resp));
                return;
            }
            Some(room) => room,
        };
        match room.try_send(msg) {
            Ok(_) => {}
            Err(_) => {
                warn!("Player attempted to join closed room: {}", &room_key);
                let err_resp = GameMessage::Error {
                    message: "Requested room was closed due to being empty too long".to_string(),
                };
                addr.do_send(SocketGameMessage(err_resp));
            }
        };
    }
}

impl Handler<CreateRoom> for OnitamaServer {
    type Result = ();
    fn handle(&mut self, msg: CreateRoom, _: &mut Self::Context) {
        println!("Server received create room request");
        let room_key = match self.new_room_code() {
            Some(code) => code,
            None => {
                let message = "Too many active rooms, try again later".to_string();
                msg.addr.do_send(SocketGameMessage(GameMessage::Error { message }));
                return;
            }
        };
        let room = OnitamaRoom::new(room_key.clone()).start();
        self.rooms.insert(room_key.clone(), room.clone());
        let msg = JoinRoom {
            addr: msg.addr,
            room_key,
            token: msg.token,
        };
        room.do_send(msg);
    }
}
