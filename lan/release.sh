#!/usr/bin/env bash
# Builds the release packages into release/:
#   onitama-windows-x64.zip  (needs gcc-mingw-w64-x86-64 to cross-compile the .exe)
#   onitama-linux-x64.tar.gz
# Usage: lan/release.sh [path/to/cards.json]   (defaults to onitamalib/cards.json)
set -euo pipefail
cd "$(dirname "$0")/.."
CARDS="$(realpath "${1:-onitamalib/cards.json}")"
export RUSTUP_TOOLCHAIN=nightly-2023-07-01
export NODE_OPTIONS=--openssl-legacy-provider
export REACT_APP_LOCAL_AI=true GENERATE_SOURCEMAP=false

rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal -t wasm32-unknown-unknown -t x86_64-pc-windows-gnu
command -v wasm-pack >/dev/null || cargo install wasm-pack
command -v wasm-bindgen >/dev/null || cargo install wasm-bindgen-cli --version 0.2.100 --locked

yarn install --frozen-lockfile --ignore-scripts
ln -sf "$(command -v wasm-pack)" node_modules/.bin/wasm-pack
yarn build
cargo build --release --bin onitamaserver

echo "Checking $CARDS"
set +e
CARDS_FILE="$CARDS" PORT=18999 timeout 3 target/release/onitamaserver >/dev/null
status=$?
set -e
if [ "$status" -ne 124 ]; then
  CARDS_FILE="$CARDS" PORT=18999 timeout 3 target/release/onitamaserver || true
  echo "The cards file was rejected, see the message above."
  exit 1
fi

rm -rf release && mkdir -p release/linux/onitama release/windows/onitama
cp target/release/onitamaserver lan/serve.sh release/linux/onitama/
cp -r build release/linux/onitama/build
cp "$CARDS" release/linux/onitama/cards.json
cp public/card-editor.html release/linux/onitama/card-editor.html
tar -C release/linux -czf release/onitama-linux-x64.tar.gz onitama

if command -v x86_64-w64-mingw32-gcc >/dev/null; then
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
    cargo build --release --target x86_64-pc-windows-gnu --bin onitamaserver
  x86_64-w64-mingw32-strip -o release/windows/onitama/onitamaserver.exe \
    target/x86_64-pc-windows-gnu/release/onitamaserver.exe
  cp -r build release/windows/onitama/build
  cp "$CARDS" release/windows/onitama/cards.json
  cp public/card-editor.html release/windows/onitama/card-editor.html
  cp lan/windows/start.bat lan/windows/edit-cards.bat lan/windows/HOW-TO-ADD-CARDS.txt release/windows/onitama/
  (cd release/windows && python3 -c "import shutil; shutil.make_archive('../onitama-windows-x64', 'zip', '.', 'onitama')")
else
  echo "mingw-w64 not found: skipping the Windows package"
fi
rm -rf release/linux release/windows
ls -la release
