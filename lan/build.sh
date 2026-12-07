#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RUSTUP_TOOLCHAIN=nightly-2023-07-01
export NODE_OPTIONS=--openssl-legacy-provider
export REACT_APP_LOCAL_AI=true GENERATE_SOURCEMAP=false

rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal -t wasm32-unknown-unknown
command -v wasm-pack >/dev/null || cargo install wasm-pack
command -v wasm-bindgen >/dev/null || cargo install wasm-bindgen-cli --version 0.2.100 --locked

yarn install --frozen-lockfile --ignore-scripts
ln -sf "$(command -v wasm-pack)" node_modules/.bin/wasm-pack
yarn build
cargo build --release --bin onitamaserver

rm -rf lan/dist && mkdir -p lan/dist
cp target/release/onitamaserver lan/dist/
cp -r build lan/dist/build
cp lan/serve.sh lan/dist/
cp onitamalib/cards.json lan/dist/cards.json
tar -C lan -czf onitama-lan.tar.gz dist
echo "Built onitama-lan.tar.gz"
