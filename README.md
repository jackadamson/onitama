# Onitama: LAN play, room codes and a card editor

A fork of [jackadamson/onitama](https://github.com/jackadamson/onitama), the web version of the board game
Onitama. This fork makes it easy to **host a game on your own network** and to **add your own cards and card
sets without rebuilding anything**.

The original site is at [https://onitama.app/](https://onitama.app/).

## What this fork adds

| Feature | What it does |
| --- | --- |
| **Host it yourself** | A release package you unzip and run. Players on the same wifi open the address it prints. No internet or account needed. |
| **4-digit room codes** | Create a room and share its 4-digit code. The other player taps **Join Room** and types it. A **Share Code** button in the game shows the code again. |
| **Reliable reconnects** | Backgrounding a phone or switching tabs no longer leaves a "ghost" player in the room. Each browser keeps its own seat and takes it back when it reconnects, and the server drops dead connections after about 20 seconds. |
| **Works over plain HTTP** | The upstream app crashed to a blank page when opened by a LAN IP address, because browsers hide service workers on non-HTTPS addresses. |
| **Cards and sets are data** | All cards and sets live in `cards.json`. The server reads it at startup and the browsers download it from the server, so editing a card needs **no rebuild**. |
| **Card editor** | An offline, single-file web page (`card-editor.html`) that shows each card as a clickable 5×5 grid. Add, edit, mirror, reorder and delete cards, and add your own sets. |
| **Master and Student moves** | A card can give the Master (king) and the Students (pawns) different move patterns, or no moves at all for the Master. |
| **Moving the opponent's Master** | A card can let you move the opponent's Master, as on the "OR" cards that show an upside-down Master. |

## Quick start (play on the same wifi)

Download the package for the computer that will host the game from the
[Releases page](../../releases).

**Windows**

1. Unzip `onitama-windows-x64.zip`.
2. Double-click `start.bat`. If Windows asks about the firewall, allow it on private networks.
3. The window prints one or more addresses, such as `http://192.168.1.20:8080`.
4. Everyone on the same wifi opens that address in a browser (phones included).
5. One player taps **Online Multiplayer** and shares the 4-digit code. The other taps **Join Room** and enters it.

`start.bat` tries ports 8765, 5055, 3000, 9090 and 8080 in turn and prints the address for the first one that
opens. Close the window to stop the server.

**Linux**

```bash
tar xzf onitama-linux-x64.tar.gz
./onitama/serve.sh          # PORT=9000 ./onitama/serve.sh to change the port (default 8080)
```

**Notes**

- Only devices that can reach the host's address can play. Two phones on different networks need a tunnel or a
  public server, which this project does not set up.
- Room codes are four digits, so they are easy to guess. That is fine on a home network. If you expose the
  server to the internet, put it behind something that restricts access.
- Rooms live in the server's memory. Restarting the server ends every game.

## Custom cards and sets

Everything about cards is in one file, `cards.json`, which sits next to the server. To change the cards:

1. Open `card-editor.html` from the package folder (Windows: double-click `edit-cards.bat`). It works offline.
2. Click **Open cards.json…** and choose the file in the package folder.
3. Click a card to edit it, or **+ Card** under a set to add one. Click the tiles the card allows. Use
   **+ Add set** for a new set.
4. **Save** over `cards.json`, restart the server and reload the game on every device.

If the page is opened from the running server (`http://<address>/card-editor.html`), it loads the live
`cards.json` automatically.

The server checks the file when it starts. If anything is wrong it refuses to start and prints what to fix,
for example `Card 'Gale' has an invalid move (9, 9)`.

### Editor tips

- The centre tile is the piece being moved. **Up is forward** from the Red (bottom) player's view. Blue's
  moves are flipped automatically.
- **Mirror copy** makes the left/right twin of a card.
- **Master (king) moves differently from Students** adds a second grid. Leave the Master grid empty if the
  Master cannot use the card.
- **You may move the opponent's Master with this card** adds a grid for where their Master can go.
- **Show wider range (±4)** is for moves longer than two squares.
- Cards inside a set appear in the Settings screen in the order shown in the editor.

### `cards.json` format

```json
{
  "sets": [
    { "id": "Base", "name": "Base Game" }
  ],
  "cards": [
    { "name": "Tiger", "set": "Base", "direction": "Balanced", "moves": [[0, -2], [0, 1]] },
    {
      "name": "Mind",
      "set": "Base",
      "direction": "Balanced",
      "moves": [[0, -1]],
      "master_moves": [],
      "opponent_master_moves": [[0, 1]]
    }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `sets[].id` | Short stable id (letters, digits, `-`, `_`; up to 32). Settings remembers disabled sets by id, so don't rename it. |
| `sets[].name` | Name shown in Settings (up to 40 characters). |
| `cards[].name` | Unique name, case-insensitive, up to 24 characters. |
| `cards[].set` | The `id` of a set. |
| `cards[].direction` | `Left`, `Right` or `Balanced`: which side the card's stamp is on. |
| `cards[].moves` | `[x, y]` offsets for Students. `x` is to the right and `y` is **negative for forward**, as seen by the player holding the card. Each offset is within ±4 and not `[0, 0]`. |
| `cards[].master_moves` | Optional. If present, the Master uses these instead of `moves`. An empty list means the Master cannot use the card. |
| `cards[].opponent_master_moves` | Optional. Offsets, from the card holder's side, for moving **the opponent's** Master. |

Cards in a set appear in Settings in file order. At least 5 cards are needed in total. A game uses the
cards of the sets that are enabled in Settings; if they total fewer than 5 cards, all cards are used.

### Rules for moving the opponent's Master

When a card has `opponent_master_moves`, you may pick the opponent's Master as the piece to move:

- It moves by one of the card's offsets, measured from your side of the board (Blue's offsets are flipped like
  any other).
- It cannot land on the opponent's own pieces. It **can** land on yours and capture them.
- If it captures **your** Master, or lands on **your** temple square, **its owner wins**.
- The card is played and swapped with the spare card as usual. If it is your only legal move, you don't have
  to discard.

## Included cards

`onitamalib/cards.json` on this fork's `master` holds **63 cards in 4 sets**. Moves are `(x, y)` offsets as seen by the player holding the card: `x` is to the right and negative `y` is forward. Some cards give the Master (king) a different pattern from the Students (pawns).

### Base Game (16)

| Card | Stamp | Students' moves | Master's moves |
| --- | --- | --- | --- |
| Boar | Balanced | (0,-1) (1,0) (-1,0) | same |
| Crab | Balanced | (0,-1) (-2,0) (2,0) | same |
| Elephant | Balanced | (1,0) (-1,-1) (1,-1) (-1,0) | same |
| Dragon | Balanced | (-2,-1) (-1,1) (2,-1) (1,1) | same |
| Monkey | Balanced | (-1,-1) (1,-1) (-1,1) (1,1) | same |
| Tiger | Balanced | (0,-2) (0,1) | same |
| Crane | Balanced | (0,-1) (1,1) (-1,1) | same |
| Mantis | Balanced | (-1,-1) (1,-1) (0,1) | same |
| Eel | Left | (1,0) (-1,-1) (-1,1) | same |
| Cobra | Right | (-1,0) (1,-1) (1,1) | same |
| Frog | Left | (-2,0) (-1,-1) (1,1) | same |
| Rabbit | Right | (1,-1) (2,0) (-1,1) | same |
| Goose | Left | (-1,0) (-1,-1) (1,0) (1,1) | same |
| Rooster | Right | (1,0) (1,-1) (-1,0) (-1,1) | same |
| Horse | Left | (0,-1) (-1,0) (0,1) | same |
| Ox | Right | (0,-1) (1,0) (0,1) | same |

### Sensei's Path (16)

| Card | Stamp | Students' moves | Master's moves |
| --- | --- | --- | --- |
| Giraffe | Balanced | (-2,-1) (2,-1) (0,1) | same |
| Kirin | Balanced | (0,2) (1,-2) (-1,-2) | same |
| Phoenix | Balanced | (-2,0) (-1,-1) (1,-1) (2,0) | same |
| Turtle | Balanced | (-2,0) (-1,1) (1,1) (2,0) | same |
| Bear | Left | (1,1) (0,-1) (-1,-1) | same |
| Panda | Right | (-1,1) (0,-1) (1,-1) | same |
| Dog | Left | (-1,-1) (-1,0) (-1,1) | same |
| Fox | Right | (1,-1) (1,0) (1,1) | same |
| Iguana | Left | (1,1) (0,-1) (-2,-1) | same |
| Tanuki | Right | (-1,1) (0,-1) (2,-1) | same |
| Rat | Left | (1,1) (0,-1) (-1,0) | same |
| Mouse | Right | (-1,1) (0,-1) (1,0) | same |
| Otter | Left | (2,0) (1,1) (-1,-1) | same |
| Sable | Right | (-2,0) (-1,1) (1,-1) | same |
| Viper | Left | (1,1) (0,-1) (-2,0) | same |
| SeaSnake | Right | (-1,1) (0,-1) (2,0) | same |

### Promotional Cards (17)

| Card | Stamp | Students' moves | Master's moves |
| --- | --- | --- | --- |
| Sheep | Left | (1,0) (0,1) (-1,-1) | same |
| Goat | Right | (-1,0) (0,1) (1,-1) | same |
| Lobster | Balanced | (-1,-1) (-1,2) (1,-1) (1,2) | same |
| Steer | Balanced | (1,0) (-1,1) (1,1) (-1,0) | same |
| Centipede | Left | (-1,0) (0,-1) (2,2) | same |
| Hornet | Right | (-2,2) (0,-1) (1,0) | same |
| Serow | Left | (-2,0) (0,-1) (0,2) (1,0) | same |
| Cat | Right | (-1,0) (0,-1) (0,2) (2,0) | same |
| Nessie | Balanced | (-2,-1) (2,0) (-1,1) (1,1) | same |
| Butterfly | Balanced | (-2,-1) (2,-1) (0,1) | same |
| Moth | Balanced | (-2,1) (2,1) (0,-1) | same |
| Whale | Balanced | (0,-1) (0,1) (-2,0) (2,0) | same |
| Cricket | Balanced | (-2,0) (2,0) (0,2) | same |
| Sasori | Balanced | (-2,0) (2,0) | (-1,-2) (1,-2) |
| Doe | Balanced | (-2,0) (2,0) | (0,-1) |
| Stag | Balanced | (0,-1) | (-2,-2) (2,-2) |
| Kumo | Balanced | (-1,-1) (1,-1) | (-2,0) (2,0) |

### Original JP (14)

| Card | Stamp | Students' moves | Master's moves |
| --- | --- | --- | --- |
| Boar (JP) | Balanced | (0,-1) (0,1) | same |
| Dog (JP) | Balanced | (-1,-1) (-1,0) (-1,1) | same |
| Dragon (JP) | Balanced | (-1,-1) (-1,0) (1,0) (1,-1) | same |
| Frog (JP) | Balanced | (0,-1) | (-2,-1) (2,-1) |
| Ostrich (JP) | Balanced | (-2,-2) (2,-2) | (0,-1) |
| Horse (JP) | Balanced | (-1,-1) (0,-1) (1,-1) | same |
| Monkey (JP) | Balanced | (1,-1) (1,0) (1,1) | same |
| Mouse (JP) | Balanced | (-2,0) (0,-1) (2,0) | same |
| Ox (JP) | Balanced | (-1,0) (0,-1) (1,0) | same |
| Rabbit (JP) | Balanced | (-1,-1) (1,-1) (0,1) | same |
| Rooster (JP) | Balanced | (-1,1) (-1,0) (1,0) (1,-1) | same |
| Sheep (JP) | Balanced | (-1,-1) (-1,1) (1,1) (1,-1) | same |
| Snake (JP) | Balanced | (-1,1) (0,-1) (1,1) | same |
| Tiger (JP) | Balanced | (0,-2) | same |

## Building from source

The release script builds both packages into `release/`:

```bash
lan/release.sh                       # uses onitamalib/cards.json
lan/release.sh path/to/cards.json    # bundles a different card list
```

It needs:

- Rust, with the pinned toolchain `nightly-2023-07-01` (newer toolchains produce WebAssembly that the project's
  webpack 5 setup cannot read). The script installs it with `rustup`.
- `wasm-pack` and `wasm-bindgen-cli` 0.2.100 (installed with `cargo install` if missing).
- Node.js with Yarn. Built with Node 22; on Node 17+ the script sets `NODE_OPTIONS=--openssl-legacy-provider`.
- For the Windows package: `gcc-mingw-w64-x86-64` (for example `apt install gcc-mingw-w64-x86-64`) to
  cross-compile the `.exe`. Without it, only the Linux package is built.

It validates the card file by starting the server on it before packaging.

### Development

1. `yarn install`
2. Start the backend with `cargo run --bin onitamaserver`
3. Start the frontend with `yarn start` and visit [http://localhost:3000](http://localhost:3000)

For single-player work without the backend, use `yarn start-local-ai`.

### Tests

```bash
cargo test -p onitamalib
```

This runs the library's unit tests, including data validation for `cards.json`, and the integration tests for
Master, Student and opponent-Master moves.

## Notes from the original project

### Local AI

The default Dockerfile disables server-side AI and instead compiles the AI agent to WebAssembly, running in a
JS WebWorker. `Dockerfile.remoteai` runs the agent in the server process instead:

```bash
docker build -t onitama:remoteai -f Dockerfile.remoteai .
```

### Docker

The upstream Dockerfiles are kept as they were. They have **not** been updated or tested for this fork's changes
(pinned toolchain, `cards.json` loading), so use the release packages above to host a game.

## Credits and licence

Onitama is a game designed by Shimpei Sato and published by Arcane Wonders. This is an unofficial fan
implementation: the web app and server are by [Jack Adamson](https://github.com/jackadamson/onitama) under the MIT
licence (see `LICENSE`), and this fork's additions are released under the same licence. Card names and move
patterns belong to their respective owners.
