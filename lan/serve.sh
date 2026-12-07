#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
PORT="${PORT:-8080}"
BIN="./onitamaserver"
[ -x "$BIN" ] || BIN="../target/release/onitamaserver"
[ -d build ] || ln -sfn ../build build

print_lan_addresses() {
  local addrs
  addrs=$( (hostname -I 2>/dev/null || ifconfig 2>/dev/null | awk '/inet /{print $2}') | tr ' ' '\n' | grep -E '^(10\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.)' || true)
  echo "Onitama is starting. On the same wifi, open one of:"
  for a in $addrs; do echo "  http://$a:$PORT"; done
}

print_lan_addresses
PORT="$PORT" RUST_LOG=warn exec "$BIN"
