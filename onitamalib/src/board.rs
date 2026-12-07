use crate::CardSet;
use enum_iterator::IntoEnumIterator;
use rand::prelude::*;

use crate::models::{Board, Card, GameSquare, GameState, Move, Player, Point};

impl Board {
    pub fn try_move(&self, game_move: Move) -> Result<GameState, String> {
        let (blue_king, blue_pawns, blue_hand, red_king, red_pawns, red_hand, spare_card, turn) =
            match self {
                Board {
                    blue_king,
                    blue_pawns,
                    blue_hand,
                    red_king,
                    red_pawns,
                    red_hand,
                    spare_card,
                    turn,
                } => (
                    blue_king, blue_pawns, blue_hand, red_king, red_pawns, red_hand, spare_card,
                    turn,
                ),
            };
        let (player_king, opponent_king) = match turn {
            Player::Red => (red_king, blue_king),
            Player::Blue => (blue_king, red_king),
        };
        let player_pieces = self.player_pieces();
        let (card, src, dst) = match game_move {
            Move::Move { card, src, dst } => (card, src, dst),
            Move::Discard { card } => {
                if self.can_move() {
                    return Err(format!("Valid moves exist"));
                }
                let player_hand: [Card; 2] = self.player_hand().map(|c| match c == card {
                    true => *spare_card,
                    false => c,
                });
                let (red_hand, blue_hand) = match turn {
                    Player::Red => (player_hand, *blue_hand),
                    Player::Blue => (*red_hand, player_hand),
                };
                return Ok(GameState::Playing {
                    board: Board {
                        blue_king: *blue_king,
                        blue_pawns: *blue_pawns,
                        blue_hand,
                        red_king: *red_king,
                        red_pawns: *red_pawns,
                        red_hand,
                        spare_card: card,
                        turn: turn.invert(),
                    },
                });
            }
        };
        if !self.player_hand().contains(&card) {
            return Err("Card not in hand".to_string());
        }
        if src == *opponent_king {
            return self.try_move_opponent_master(card, dst);
        }
        if !player_pieces.contains(&Some(src)) {
            return Err("No piece at src".to_string());
        }
        if player_pieces.contains(&Some(dst)) {
            return Err("Destination occupied by your piece".to_string());
        }
        if dst.out_of_bounds() {
            return Err("Destination is out of bounds".to_string());
        }
        let raw_delta = dst - src;
        let delta = match turn {
            Player::Red => raw_delta,
            Player::Blue => -raw_delta,
        };
        let moves = card.moves_for(*player_king == src);
        if !moves.contains(&delta) {
            log::info!("Attempted {:?} with card {:?}", &delta, &card);
            return Err("Move not valid for card".to_string());
        }
        let goal_square = match turn {
            Player::Red => Point { x: 2, y: 0 },
            Player::Blue => Point { x: 2, y: 4 },
        };
        let moving_king = *player_king == src;
        let player_pawns = self.player_pawns().map(|pawn| match pawn {
            None => None,
            Some(pawn) if pawn == src => Some(dst),
            Some(pawn) => Some(pawn),
        });
        let opponent_pawns = self.opponent_pawns().map(|pawn| match pawn {
            None => None,
            Some(pawn) if pawn == dst => None,
            Some(pawn) => Some(pawn),
        });
        let player_hand: [Card; 2] = self.player_hand().map(|c| match c == card {
            true => *spare_card,
            false => c,
        });
        let player_king = match moving_king {
            true => dst,
            false => *player_king,
        };
        let board = match self.turn {
            Player::Red => Board {
                blue_king: *blue_king,
                blue_pawns: opponent_pawns,
                blue_hand: *blue_hand,
                red_king: player_king,
                red_pawns: player_pawns,
                red_hand: player_hand,
                spare_card: card,
                turn: Player::Blue,
            },
            Player::Blue => Board {
                blue_king: player_king,
                blue_pawns: player_pawns,
                blue_hand: player_hand,
                red_king: *red_king,
                red_pawns: opponent_pawns,
                red_hand: *red_hand,
                spare_card: card,
                turn: Player::Red,
            },
        };
        if dst == *opponent_king {
            Ok(GameState::Finished {
                winner: *turn,
                board,
            })
        } else if moving_king && dst == goal_square {
            Ok(GameState::Finished {
                winner: *turn,
                board,
            })
        } else {
            Ok(GameState::Playing { board })
        }
    }
    fn try_move_opponent_master(&self, card: Card, dst: Point) -> Result<GameState, String> {
        let turn = self.turn;
        let src = *self.opponent_king();
        if dst.out_of_bounds() {
            return Err("Destination is out of bounds".to_string());
        }
        if self.opponent_pieces().contains(&Some(dst)) {
            return Err("Destination occupied by the controlled player's own piece".to_string());
        }
        let raw_delta = dst - src;
        let delta = match turn {
            Player::Red => raw_delta,
            Player::Blue => -raw_delta,
        };
        let allowed = card
            .opponent_master_moves()
            .map_or(false, |moves| moves.contains(&delta));
        if !allowed {
            return Err("Move not valid for card".to_string());
        }
        let captured_player_king = dst == *self.player_king();
        let owners_goal = match turn {
            Player::Red => Point { x: 2, y: 4 },
            Player::Blue => Point { x: 2, y: 0 },
        };
        let player_pawns = self.player_pawns().map(|pawn| match pawn {
            Some(pawn) if pawn == dst => None,
            other => other,
        });
        let player_hand: [Card; 2] = self.player_hand().map(|c| match c == card {
            true => self.spare_card,
            false => c,
        });
        let board = match turn {
            Player::Red => Board {
                blue_king: dst,
                blue_pawns: self.blue_pawns,
                blue_hand: self.blue_hand,
                red_king: self.red_king,
                red_pawns: player_pawns,
                red_hand: player_hand,
                spare_card: card,
                turn: Player::Blue,
            },
            Player::Blue => Board {
                blue_king: self.blue_king,
                blue_pawns: player_pawns,
                blue_hand: player_hand,
                red_king: dst,
                red_pawns: self.red_pawns,
                red_hand: self.red_hand,
                spare_card: card,
                turn: Player::Red,
            },
        };
        if captured_player_king || dst == owners_goal {
            Ok(GameState::Finished {
                winner: turn.invert(),
                board,
            })
        } else {
            Ok(GameState::Playing { board })
        }
    }
    fn new_from_cards(cards: Vec<Card>) -> Board {
        let mut cards = cards.into_iter();
        let pawn_xs: [i8; 4] = [0, 1, 3, 4];
        Board {
            blue_king: Point { x: 2, y: 0 },
            blue_pawns: pawn_xs.map(|x| Some(Point { x, y: 0 })),

            blue_hand: [cards.next().unwrap(), cards.next().unwrap()],
            red_king: Point { x: 2, y: 4 },
            red_pawns: pawn_xs.map(|x| Some(Point { x, y: 4 })),
            red_hand: [cards.next().unwrap(), cards.next().unwrap()],
            spare_card: cards.next().unwrap(),
            turn: Player::Red,
        }
    }
    pub fn new() -> Board {
        let mut rng = thread_rng();
        let mut cards: Vec<Card> = Card::into_enum_iter().collect();
        cards.shuffle(&mut rng);
        Board::new_from_cards(cards)
    }
    pub fn new_from_card_sets(card_sets: &[CardSet]) -> Board {
        if card_sets.is_empty() {
            Board::new()
        } else {
            let mut cards = Vec::new();
            for set in card_sets {
                cards.append(&mut set.cards());
            }
            let mut rng = thread_rng();
            cards.shuffle(&mut rng);
            Board::new_from_cards(cards)
        }
    }
    pub fn to_grid(&self) -> [[GameSquare; 5]; 5] {
        let mut grid = [[GameSquare::Empty; 5]; 5];
        for Point { x, y } in self.blue_pawns.iter().filter_map(|p| *p) {
            grid[y as usize][x as usize] = GameSquare::BluePawn;
        }
        for Point { x, y } in self.red_pawns.iter().filter_map(|p| *p) {
            grid[y as usize][x as usize] = GameSquare::RedPawn;
        }
        let Point { x, y } = self.red_king;
        grid[y as usize][x as usize] = GameSquare::RedKing;
        let Point { x, y } = self.blue_king;
        grid[y as usize][x as usize] = GameSquare::BlueKing;
        grid
    }
    pub fn can_move(&self) -> bool {
        let player_pieces = self.player_pieces();
        let king = *self.player_king();
        for src in player_pieces.iter().filter_map(|src| *src) {
            for card in self.player_hand() {
                for raw_delta in card.moves_for(src == king) {
                    let delta = match self.turn {
                        Player::Red => raw_delta,
                        Player::Blue => -raw_delta,
                    };
                    let dst = delta + src;
                    if dst.in_bounds() && !player_pieces.contains(&Some(dst)) {
                        return true;
                    }
                }
            }
        }
        let opponent_pieces = self.opponent_pieces();
        let opponent_king = *self.opponent_king();
        for card in self.player_hand() {
            for raw_delta in card.opponent_master_moves().unwrap_or_default() {
                let delta = match self.turn {
                    Player::Red => raw_delta,
                    Player::Blue => -raw_delta,
                };
                let dst = delta + opponent_king;
                if dst.in_bounds() && !opponent_pieces.contains(&Some(dst)) {
                    return true;
                }
            }
        }
        false
    }
}

impl GameState {
    pub fn new() -> GameState {
        GameState::Playing {
            board: Board::new(),
        }
    }
    pub fn new_from_card_sets(card_sets: &Vec<CardSet>) -> GameState {
        GameState::Playing {
            board: Board::new_from_card_sets(card_sets),
        }
    }
}

impl Board {
    pub fn player_hand(&self) -> &[Card; 2] {
        match self.turn {
            Player::Red => &self.red_hand,
            Player::Blue => &self.blue_hand,
        }
    }
    pub fn opponent_hand(&self) -> &[Card; 2] {
        match self.turn.invert() {
            Player::Red => &self.red_hand,
            Player::Blue => &self.blue_hand,
        }
    }
}

impl Board {
    pub fn player_pawns(&self) -> &[Option<Point>; 4] {
        match self.turn {
            Player::Red => &self.red_pawns,
            Player::Blue => &self.blue_pawns,
        }
    }
    pub fn opponent_pawns(&self) -> &[Option<Point>; 4] {
        match self.turn.invert() {
            Player::Red => &self.red_pawns,
            Player::Blue => &self.blue_pawns,
        }
    }
}

impl Board {
    pub fn player_king(&self) -> &Point {
        match self.turn {
            Player::Red => &self.red_king,
            Player::Blue => &self.blue_king,
        }
    }
    pub fn opponent_king(&self) -> &Point {
        match self.turn.invert() {
            Player::Red => &self.red_king,
            Player::Blue => &self.blue_king,
        }
    }
}

impl Board {
    pub fn player_pieces(&self) -> [Option<Point>; 5] {
        let mut pieces: [Option<Point>; 5] = [None; 5];
        pieces[1..].copy_from_slice(&*self.player_pawns());
        pieces[0] = Some(*self.player_king());
        pieces
    }
    pub fn opponent_pieces(&self) -> [Option<Point>; 5] {
        let mut pieces: [Option<Point>; 5] = [None; 5];
        pieces[1..].copy_from_slice(&*self.opponent_pawns());
        pieces[0] = Some(*self.opponent_king());
        pieces
    }
}

impl Board {
    pub fn red_pieces(&self) -> [Option<Point>; 5] {
        let mut pieces: [Option<Point>; 5] = [None; 5];
        pieces[..4].copy_from_slice(self.red_pawns.as_ref());
        pieces[4] = Some(self.red_king);
        pieces
    }
    pub fn blue_pieces(&self) -> [Option<Point>; 5] {
        let mut pieces: [Option<Point>; 5] = [None; 5];
        pieces[..4].copy_from_slice(self.blue_pawns.as_ref());
        pieces[4] = Some(self.blue_king);
        pieces
    }
}

impl GameState {
    pub fn finished(&self) -> bool {
        match self {
            GameState::Playing { .. } => false,
            GameState::Finished { .. } => true,
        }
    }
    pub fn try_move(&self, game_move: Move) -> Result<GameState, String> {
        match self {
            GameState::Playing { board } => board.try_move(game_move),
            GameState::Finished { .. } => Err("Game already finished".to_string()),
        }
    }
}
