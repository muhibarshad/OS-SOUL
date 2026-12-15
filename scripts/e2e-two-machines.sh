#!/usr/bin/env bash
# End-to-end test with the real `uds` binary: two "machines" (separate homes
# and data dirs) share one git remote. Machine A captures its environment and
# syncs; machine B pulls it, restores the dotfiles and gets an install script
# for the missing packages; then both keep syncing without conflicts.
#
#   cargo build --release && scripts/e2e-two-machines.sh
set -euo pipefail

UDS="${UDS_BIN:-$(cd "$(dirname "$0")/.." && pwd)/target/release/uds}"
[ -x "$UDS" ] || { echo "build first: cargo build --release"; exit 1; }
WORK="$(mktemp -d)"
trap 'kill ${DAEMON_PID:-0} 2>/dev/null || true; rm -rf "$WORK"' EXIT
pass() { echo "  ok  $*"; }
fail() { echo "FAIL  $*"; exit 1; }

git init -q --bare "$WORK/remote.git"
REMOTE="file://$WORK/remote.git"

machine() { # name -> sets env for that machine
  export HOME="$WORK/$1/home" UDS_HOME="$WORK/$1/data" UDS_MACHINE_NAME="$1"
  export UDS_PACKAGES_FROM="$WORK/$1/packages.json" UDS_SKIP_DESKTOP=1
  mkdir -p "$HOME"
}

echo "== machine A: capture and push"
machine laptop-a
mkdir -p "$HOME/.config/nvim" "$HOME/.ssh"
printf 'export EDITOR=nvim\nalias gs="git status"\n' > "$HOME/.bashrc"
printf '[user]\n  name = Muhib\n' > "$HOME/.gitconfig"
printf 'vim.opt.number = true\n' > "$HOME/.config/nvim/init.lua"
printf -- '-----BEGIN OPENSSH PRIVATE KEY-----\nkey\n-----END OPENSSH PRIVATE KEY-----\n' > "$HOME/.ssh/id_ed25519"
cat > "$UDS_PACKAGES_FROM" <<'J'
[{"manager":"apt","name":"git","version":"1:2.43.0"},
 {"manager":"apt","name":"ripgrep","version":"14.1.0"},
 {"manager":"snap","name":"code","version":"1.95","remote":"classic"},
 {"manager":"npm","name":"typescript","version":"5.6.3"}]
J
"$UDS" remote "$REMOTE" >/dev/null
"$UDS" snapshot -m "laptop A setup" | grep -q "4 packages" && pass "A snapshot has 4 packages"
"$UDS" show "$("$UDS" list | awk '{print $1; exit}')" | grep -q id_ed25519 && fail "private key captured as dotfile"
pass "private key not captured as a dotfile"
"$UDS" sync | grep -q "Pushed" && pass "A pushed to the remote"
A_SNAP="$("$UDS" list | awk '{print $1; exit}')"

echo "== machine B: pull and restore"
machine desktop-b
printf 'export EDITOR=nano\n' > "$HOME/.bashrc"
echo '[{"manager":"apt","name":"git","version":"1:2.43.0"}]' > "$UDS_PACKAGES_FROM"
"$UDS" remote "$REMOTE" >/dev/null
"$UDS" snapshot -m "desktop B before" >/dev/null
"$UDS" sync >/dev/null
"$UDS" machines | grep -q laptop-a && pass "B sees machine A after sync"
"$UDS" list --all | grep -q "$A_SNAP" && pass "B has A's snapshot"
"$UDS" restore "$A_SNAP" --dry-run | grep -q "3 package(s) missing" && pass "dry run lists 3 missing packages"
grep -q nano "$HOME/.bashrc" && pass "dry run changed nothing"
OUT="$("$UDS" restore "$A_SNAP")"
echo "$OUT" | sed 's/^/      /'
grep -q nvim "$HOME/.bashrc" && pass "B's ~/.bashrc restored from A"
[ -f "$HOME/.config/nvim/init.lua" ] && pass "B got ~/.config/nvim/init.lua"
BACKUP="$(echo "$OUT" | sed -n 's/^Backups of overwritten files: //p')"
grep -q nano "$BACKUP/.bashrc" && pass "B's old ~/.bashrc kept as a backup"
SCRIPT="$(ls "$UDS_HOME"/restores/*.sh | head -1)"
grep -q "sudo apt-get install -y ripgrep" "$SCRIPT" && grep -q "snap install code --classic" "$SCRIPT" \
  && grep -q "npm install -g typescript@5.6.3" "$SCRIPT" && pass "install script covers apt, snap and npm"
bash -n "$SCRIPT" && pass "install script is valid bash"

echo "== both machines keep syncing"
"$UDS" snapshot -m "desktop B after restore" >/dev/null && "$UDS" sync >/dev/null
machine laptop-a
echo 'alias ll="ls -la"' >> "$HOME/.bashrc"
"$UDS" snapshot -m "laptop A new alias" >/dev/null
"$UDS" sync >/dev/null && pass "A synced after B pushed (no conflict)"
[ "$("$UDS" list --all | grep -c desktop-b)" = 2 ] && pass "A sees both of B's snapshots"
machine desktop-b
"$UDS" sync >/dev/null
[ "$("$UDS" list --all | wc -l)" = 4 ] && pass "B sees all 4 snapshots"

echo "== daemon on machine A"
machine laptop-a
export UDS_ADDR=127.0.0.1:18891
"$UDS" daemon --no-watch 2>"$WORK/daemon.log" & DAEMON_PID=$!
for _ in $(seq 1 50); do curl -sf "http://$UDS_ADDR/health" >/dev/null && break; sleep 0.1; done
curl -sf "http://$UDS_ADDR/health" | grep -q '"hostname":"laptop-a"' && pass "daemon /health"
[ "$(curl -s -o /dev/null -w '%{http_code}' "http://$UDS_ADDR/api/v1/machines")" = 401 ] && pass "API refuses calls without the token"
TOKEN="$("$UDS" token)"
curl -sf -H "Authorization: Bearer $TOKEN" "http://$UDS_ADDR/api/v1/machines" | python3 -c '
import json,sys; d=json.load(sys.stdin)["data"]; assert len(d)==2, d; print("  ok  API lists both machines:", ", ".join(m["hostname"] for m in d))'
LINK="$("$UDS" connect --dashboard https://example.test | grep '#connect=')"
python3 - "$LINK" "$TOKEN" <<'P' && pass "uds connect link carries daemon URL and token"
import base64, json, sys
frag = sys.argv[1].split("#connect=")[1]
d = json.loads(base64.urlsafe_b64decode(frag + "=" * (-len(frag) % 4)))
assert d["url"] == "http://127.0.0.1:18891" and d["token"] == sys.argv[2], d
P
echo "ALL PASSED"
