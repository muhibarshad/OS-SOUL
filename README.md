# UDS: OS Soul Transporter

Move the "soul" of your Linux developer machine to another machine: installed
packages, dotfiles, desktop settings and secrets. UDS captures them into
snapshots, syncs them between your machines through a git repository you
own, and restores them anywhere, with a live dashboard that shows changes the
moment they happen.

```
laptop A                          git remote (yours)                    desktop B
uds daemon ──snapshot──► repo/ ──push──►  machines/A/…  ──pull──► repo/ ──restore──► ~/.bashrc, ~/.config/…
   │ watches ~/.bashrc, ~/.config/nvim, dpkg/snap/flatpak …                         + install script for
   ▼                                                                                   missing packages
dashboard (Next.js, can be hosted on Vercel) ◄── WebSocket: file_changed, packages_changed, snapshot_* …
```

## What it does

- **Captures** packages from apt (manually installed only), snap, flatpak,
  pip (user), npm (global), cargo and brew; tracked dotfiles and config
  directories; and GNOME desktop settings (`dconf dump /`).
- **Never stores secrets as plain dotfiles.** SSH and GPG private keys, cloud
  credentials and similar files are skipped by capture and go into an
  encrypted vault instead (Argon2id + XChaCha20-Poly1305).
- **Watches in real time.** Editing a tracked file pushes a `file_changed`
  event to the dashboard at once; when edits settle (30 s) a snapshot is taken
  automatically. Installing or removing a package triggers `packages_changed`
  and a snapshot too. Turn either off in Settings.
- **Syncs through git.** Each machine writes only to its own folder
  (`machines/<id>/…`) and file contents are content-addressed
  (`objects/ab/<sha256>`), so two machines never edit the same file and sync
  does not conflict. Works with any git remote: GitHub (private repo),
  GitLab, a bare repo on a server or a USB drive.
- **Restores safely.** Dotfiles are written with a backup of anything they
  overwrite. Missing packages are collected into a reviewed bash script
  (`apt-get`, `snap`, `flatpak`, `pip`, `npm`, `cargo`, `brew`, plus
  `dconf load`). The daemon never runs `sudo`; you run the script, or pass
  `--install` on the CLI.

## Quick start

```bash
scripts/install.sh            # builds uds, installs ~/.local/bin/uds, starts the user service
uds snapshot -m "my laptop"   # capture now
uds remote git@github.com:you/my-os-soul.git   # a private repo you created
uds sync

# on the second machine
scripts/install.sh
uds remote git@github.com:you/my-os-soul.git
uds sync                      # pulls the first machine's snapshots
uds list --all
uds restore <snapshot-id> --dry-run
uds restore <snapshot-id>     # dotfiles now, prints the package install script
uds restore <snapshot-id> --install   # dotfiles and packages
```

Open the dashboard connected to your machine:

```bash
uds connect                   # prints a link with the daemon URL and token in the #fragment
```

### CLI

| Command | What it does |
|---|---|
| `uds daemon` | API on `127.0.0.1:8888`, WebSocket events, file and package watcher |
| `uds snapshot -m msg -t tag` | capture now |
| `uds list [--all]` / `uds show <id>` / `uds diff <a> <b>` | browse snapshots |
| `uds restore <id> [--dry-run] [--install] [--files-only] [--no-backup]` | restore onto this machine |
| `uds remote <url>` / `uds sync` | set the git remote, sync |
| `uds machines` | machines known through sync |
| `uds track <path>` / `uds untrack <path>` | change what is tracked |
| `uds token [--rotate]` / `uds connect [--dashboard URL]` | dashboard access |

Data lives in `~/.local/share/uds` (override with `UDS_HOME`). The API token
is in `~/.local/share/uds/token` (mode 600).

## Dashboard

`web/` is a Next.js 14 app. It talks to the daemon on your machine
(`http://127.0.0.1:8888`) with the token, and shows live events over the
WebSocket. Without a daemon (for example a visitor on the hosted site) it runs
in demo mode with sample data, clearly labelled.

```bash
cd web && npm ci && npm run dev    # http://localhost:3000
```

Hosted on Vercel: set the project root to `web/`. The daemon answers CORS and
Chrome's Private Network Access preflight, so the hosted page can reach your
local daemon. Safari blocks pages on https from calling `http://127.0.0.1`;
use Chrome, Edge or Firefox, or run the dashboard locally.

## Security model

- The daemon listens on 127.0.0.1 only. Every `/api/v1/*` call and the
  WebSocket need the token; `/health` is open and reveals only the hostname
  and version.
- Paths are stored as `~/relative` and checked on every read and write;
  `..` and absolute paths are refused. Only tracked paths can be edited
  through the API.
- Package names that are not plain package names are left out of the
  install script.

## Development and tests

```bash
cargo test                          # unit tests + full daemon test (real watcher, WebSocket, restore, vault)
cargo build --release
scripts/e2e-two-machines.sh         # two machines, one git remote: capture, sync, restore, keep syncing
scripts/e2e-dashboard.sh            # the dashboard's real API client and WebSocket code against a live daemon
cd web && npx tsc --noEmit && npm run lint && npm test && npm run build
```

`UDS_PACKAGES_FROM=<file.json>` replaces the package scan with a fixed list
and `UDS_SKIP_DESKTOP=1` skips dconf, for tests. The API is documented in
[docs/API.md](docs/API.md).

## Layout

```
crates/uds/     the daemon and CLI (Rust)
  src/capture.rs  packages, dotfiles, dconf, secret detection
  src/store.rs    content-addressed objects, manifests, machine records
  src/engine.rs   snapshots, diff, restore plans and scripts, stats
  src/sync.rs     git sync
  src/vault.rs    encrypted secrets
  src/watcher.rs  real-time file and package watching, auto snapshots
  src/api.rs      HTTP + WebSocket API
web/            dashboard (Next.js)
docs/API.md     API contract
scripts/        install and end-to-end tests
legacy/         earlier versions, kept for reference only
```
