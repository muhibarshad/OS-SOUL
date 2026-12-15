#!/usr/bin/env bash
# Build uds from this checkout, install it to ~/.local/bin and run the daemon
# as a systemd user service. No sudo needed.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
command -v cargo >/dev/null || { echo "Rust is needed: https://rustup.rs"; exit 1; }
command -v git >/dev/null || { echo "git is needed for sync: sudo apt install git"; exit 1; }
cargo build --release --manifest-path "$ROOT/Cargo.toml"
install -Dm755 "$ROOT/target/release/uds" "$HOME/.local/bin/uds"
echo "Installed $HOME/.local/bin/uds"
if command -v systemctl >/dev/null && systemctl --user show-environment >/dev/null 2>&1; then
  install -Dm644 "$ROOT/packaging/uds.service" "$HOME/.config/systemd/user/uds.service"
  systemctl --user daemon-reload
  systemctl --user enable --now uds
  echo "The daemon runs as a user service (systemctl --user status uds)."
else
  echo "Start the daemon with: uds daemon"
fi
case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) echo "Add ~/.local/bin to your PATH.";; esac
echo "Next: uds snapshot -m first && uds connect"
