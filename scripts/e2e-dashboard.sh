#!/usr/bin/env bash
# Runs the dashboard's API client and WebSocket code against a real daemon
# in a throwaway home directory.
#   cargo build --release && scripts/e2e-dashboard.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
UDS="${UDS_BIN:-$ROOT/target/release/uds}"
WORK="$(mktemp -d)"
trap 'kill ${PID:-0} 2>/dev/null || true; rm -rf "$WORK"' EXIT
export HOME="$WORK/home" UDS_HOME="$WORK/data" UDS_SKIP_DESKTOP=1 UDS_MACHINE_NAME=e2e-box
export UDS_PACKAGES_FROM="$WORK/packages.json" UDS_ADDR=127.0.0.1:18892 UDS_CHANGE_DEBOUNCE_SECS=60
mkdir -p "$HOME/.config/nvim"
printf 'export EDITOR=nvim\n' > "$HOME/.bashrc"
printf 'vim.opt.number = true\n' > "$HOME/.config/nvim/init.lua"
echo '[{"manager":"apt","name":"git","version":"1:2.43.0"},{"manager":"npm","name":"typescript","version":"5.6.3"}]' > "$UDS_PACKAGES_FROM"
"$UDS" daemon 2>"$WORK/daemon.log" & PID=$!
for _ in $(seq 1 50); do curl -sf "http://$UDS_ADDR/health" >/dev/null && break; sleep 0.1; done
TOKEN="$("$UDS" token)"
FAKE_HOME="$HOME"
REAL_HOME="$(getent passwd "$(id -un)" | cut -d: -f6)"
cd "$ROOT/web"
HOME="$REAL_HOME" UDS_E2E_URL="http://$UDS_ADDR" UDS_E2E_TOKEN="$TOKEN" UDS_E2E_HOME="$FAKE_HOME" \
  npx jest tests/integration --runInBand --forceExit --testTimeout=30000
