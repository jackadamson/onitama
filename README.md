# Onitama App
[![Docker Image CI](https://github.com/jackadamson/onitama/actions/workflows/docker-image.yml/badge.svg)](https://github.com/jackadamson/onitama/pkgs/container/onitama)

Can be played at [https://onitama.app/](https://onitama.app/)

## Roadmap

Things that could be cool to implement, that aren't done yet, and might one day get done

- [x] Show piece that last moved, and where it moved from
- [x] Say when opponent has requested a rematch
- [ ] Add chat (maybe)
- [x] Add "how to play"
- [x] Add different difficulty AIs

## Local AI

The default Dockerfile will disable server-side AI, and instead compile the AI Agent as web-assembly and run in a
JS WebWorker.

An alternate Dockerfile (`Dockerfile.remoteai`) uses server-side AI which runs the agent code in the same process that
serves the game and delivers messages for multiplayer games.

~~The server-side AI is roughly 30x faster at running Monte Carlo simulations, meaning that the hard bot is notably harder when run server side.~~  
The server side AI is roughly 2x faster, ever since swapping out the RNG used in the Monte Carlo search. Previously it was
significantly slower.

To use server-side AI, build the container with
```bash
docker build -t onitama:remoteai -f Dockerfile.remoteai .
```

As of writing this, [https://onitama.app/](https://onitama.app/) uses the **local AI** as it is
very light on server resource requirements.

## Deployment

### Run from GitHub

Pull from GitHub container registry
```bash
docker pull ghcr.io/jackadamson/onitama:latest
```

Run the container
```bash
docker run -dp 80:8080 --name onitama --rm ghcr.io/jackadamson/onitama:latest
```

### build Locally

build the container
```bash
docker build -t onitama .
```

Run the container
```bash
docker run -dp 80:8080 --name onitama --rm onitama
```

## Development

Requires Rust (nightly) and Node (v14)  

1. Install dependencies with `yarn install`  
1. Start the backend with `cargo run onitamaserver`
1. Start the frontend with `yarn start`
1. Visit [http://localhost:3000](http://localhost:3000) to see the app

To develop single-player without the backend, start the frontend with
```bash
yarn start-local-ai
```

## Local network play

Host one machine on your wifi and have the other player open its address in a browser.
No internet is needed once built.

```bash
./lan/build.sh          # one-off: produces onitama-lan.tar.gz
tar xzf onitama-lan.tar.gz && ./dist/serve.sh
```

The launcher prints the LAN address (for example `http://192.168.1.20:8080`). Both players open it,
choose Online Multiplayer, and the second player opens the invite link. Set `PORT` to change the port.

Rooms use a 4-digit code. The creator sees it in the waiting dialog; the other player types it into
"Room code" on the home screen. A phone that is backgrounded or loses its connection rejoins its old
seat automatically, and dead connections are dropped by the server after about 20 seconds.

## Adding and editing cards

Cards and card sets live in `onitamalib/cards.json` (copy it next to the server to override the built-in
cards, no rebuild needed). Open `public/card-editor.html` (served at `/card-editor.html`) to edit it by clicking
tiles. The server validates the file at startup and refuses to start with a message if something is wrong.

A card may have an optional `master_moves` list. When present, the Master (king) uses it and Students use `moves`.

A card may also have `opponent_master_moves`: offsets (from the card holder's side) to move the opponent's Master. That piece cannot land on its owner's pieces, may capture the holder's pieces, and if it captures the holder's Master or lands on the holder's temple, its owner wins.
