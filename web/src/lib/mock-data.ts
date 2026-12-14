/**
 * Demo backend: realistic sample data that mirrors docs/API.md, used when no
 * daemon is reachable (e.g. the public Vercel deployment). Write actions mutate
 * this in-memory state and emit WS-like events so the demo is interactive.
 * Nothing here touches the visitor's machine.
 */
import type {
  ActivityEvent,
  ChartData,
  ChartRange,
  DashboardMetrics,
  DeepPartial,
  FileContent,
  FileEntry,
  FileTreeNode,
  FilesRestoreRequest,
  FilesRestoreResult,
  GitFileHistory,
  HealthInfo,
  Machine,
  MachineComparison,
  Package,
  PackageDetail,
  PackageStats,
  RestorePlan,
  RestoreRequest,
  Snapshot,
  SnapshotComparison,
  Status,
  SyncResult,
  SyncStatus,
  SyncTestResult,
  UdsSettings,
  VaultAuditLog,
  VaultSecret,
  VaultStatusResponse,
  WsMessage,
} from '@/types'

const MINUTE = 60_000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR

export const DEMO_MACHINES = {
  workstation: 'a3f9c2e1-7b4d-4e8a-9c1f-2d6e8b0f4a71',
  laptop: '5c7e1d9b-3a2f-4b6c-8e0d-91f4a7c3b2e5',
} as const

type PkgSeed = [Package['manager'], string, string, string?]

// manager, name, version, description
const WORKSTATION_PACKAGES: PkgSeed[] = [
  ['apt', 'git', '1:2.43.0-1ubuntu7.1', 'fast, scalable, distributed revision control system'],
  ['apt', 'curl', '8.5.0-2ubuntu10.5', 'command line tool for transferring data with URL syntax'],
  ['apt', 'build-essential', '12.10ubuntu1', 'Informational list of build-essential packages'],
  ['apt', 'neovim', '0.9.5-6ubuntu2', 'heavily refactored vim fork'],
  ['apt', 'tmux', '3.4-1ubuntu0.1', 'terminal multiplexer'],
  ['apt', 'htop', '3.3.0-4build1', 'interactive processes viewer'],
  ['apt', 'zsh', '5.9-6ubuntu2', 'shell with lots of features'],
  ['apt', 'fzf', '0.44.1-1', 'general-purpose command-line fuzzy finder'],
  ['apt', 'jq', '1.7.1-3build1', 'lightweight and flexible command-line JSON processor'],
  ['apt', 'docker-ce', '5:27.3.1-1~ubuntu.24.04~noble', 'Docker: the open-source application container engine'],
  ['apt', 'postgresql-16', '16.6-0ubuntu0.24.04.1', "The World's Most Advanced Open Source Relational Database"],
  ['snap', 'code', '1.95.3', 'Code editing. Redefined.'],
  ['snap', 'firefox', '133.0-2', 'Mozilla Firefox web browser'],
  ['snap', 'spotify', '1.2.48.405', 'Music for everyone'],
  ['npm', 'typescript', '5.6.3', 'TypeScript is a language for application scale JavaScript development'],
  ['npm', 'pnpm', '9.14.2', 'Fast, disk space efficient package manager'],
  ['npm', 'prettier', '3.3.3', 'Prettier is an opinionated code formatter'],
  ['npm', 'tsx', '4.19.2', 'TypeScript Execute: Node.js enhanced with esbuild'],
  ['npm', 'vercel', '39.1.1', 'The command-line interface for Vercel'],
  ['pip', 'black', '24.10.0', 'The uncompromising code formatter.'],
  ['pip', 'ruff', '0.8.1', 'An extremely fast Python linter and code formatter'],
  ['pip', 'poetry', '1.8.4', 'Python dependency management and packaging made easy.'],
  ['pip', 'httpie', '3.2.4', 'HTTPie: modern, user-friendly command-line HTTP client'],
  ['pip', 'ipython', '8.29.0', 'IPython: Productive Interactive Computing'],
  ['cargo', 'bat', '0.24.0', 'A cat(1) clone with wings.'],
  ['cargo', 'eza', '0.20.10', 'A modern replacement for ls'],
  ['cargo', 'ripgrep', '14.1.1', 'ripgrep recursively searches directories for a regex pattern'],
  ['cargo', 'cargo-watch', '8.5.3', "Watches over your Cargo project's source"],
]

const RUST_EXTRAS: PkgSeed[] = [
  ['cargo', 'starship', '1.21.1', 'The minimal, blazing-fast, and infinitely customizable prompt for any shell!'],
  ['cargo', 'zoxide', '0.9.6', 'A smarter cd command for your terminal'],
]

const LAPTOP_PACKAGES: PkgSeed[] = [
  ['flatpak', 'org.mozilla.firefox', '133.0', 'Fast, Private & Safe Web Browser'],
  ['flatpak', 'com.visualstudio.code', '1.94.2', 'Code editing. Redefined.'],
  ['flatpak', 'com.spotify.Client', '1.2.47.366', 'Online music streaming service'],
  ['npm', 'typescript', '5.5.4', 'TypeScript is a language for application scale JavaScript development'],
  ['npm', 'pnpm', '9.12.3', 'Fast, disk space efficient package manager'],
  ['npm', 'prettier', '3.3.3', 'Prettier is an opinionated code formatter'],
  ['npm', 'serve', '14.2.4', 'Static file serving and directory listing'],
  ['pip', 'black', '24.8.0', 'The uncompromising code formatter.'],
  ['pip', 'ruff', '0.8.1', 'An extremely fast Python linter and code formatter'],
  ['pip', 'httpie', '3.2.4', 'HTTPie: modern, user-friendly command-line HTTP client'],
  ['pip', 'jupyterlab', '4.3.1', 'JupyterLab computational environment'],
  ['cargo', 'bat', '0.24.0', 'A cat(1) clone with wings.'],
  ['cargo', 'ripgrep', '14.1.1', 'ripgrep recursively searches directories for a regex pattern'],
  ['cargo', 'starship', '1.20.1', 'The minimal, blazing-fast, and infinitely customizable prompt for any shell!'],
]

// ---------------------------------------------------------------------------
// Dotfile contents (versions evolve across snapshots)
// ---------------------------------------------------------------------------

function bashrc(variant: 'base' | 'rust' | 'node22' | 'laptop'): string {
  const lines = [
    '# ~/.bashrc: executed by bash(1) for non-login shells.',
    '',
    "# If not running interactively, don't do anything",
    'case $- in',
    '    *i*) ;;',
    '      *) return;;',
    'esac',
    '',
    'HISTCONTROL=ignoreboth',
    'HISTSIZE=10000',
    'HISTFILESIZE=20000',
    'shopt -s histappend',
    'shopt -s checkwinsize',
    '',
    'export EDITOR=nvim',
    'export VISUAL=nvim',
    'export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"',
    '',
    '# Aliases',
    "alias ll='eza -lah --git'",
    "alias gs='git status -sb'",
    "alias gl='git log --oneline --graph --decorate -20'",
    "alias dc='docker compose'",
    "alias cat='bat --paging=never'",
    '',
    '# fzf key bindings',
    '[ -f /usr/share/doc/fzf/examples/key-bindings.bash ] && . /usr/share/doc/fzf/examples/key-bindings.bash',
  ]
  if (variant !== 'base') {
    lines.push('', '# Prompt + smarter cd', 'eval "$(starship init bash)"')
    if (variant !== 'laptop') lines.push('eval "$(zoxide init bash)"')
  }
  if (variant === 'node22') {
    lines.push(
      '',
      '# Node via fnm (switching to Node 22 LTS)',
      'export FNM_DIR="$HOME/.local/share/fnm"',
      'eval "$(fnm env --use-on-cd)"',
      'export NODE_OPTIONS="--max-old-space-size=8192"',
    )
  }
  if (variant === 'laptop') {
    lines.push('', '# Rootless containers on the laptop', 'export DOCKER_HOST=unix:///run/user/1000/podman/podman.sock')
  }
  return lines.join('\n') + '\n'
}

function gitconfig(email: string, signing: boolean): string {
  return (
    [
      '[user]',
      '\tname = Sam Rivera',
      `\temail = ${email}`,
      ...(signing ? ['\tsigningkey = ~/.ssh/id_ed25519.pub'] : []),
      '[init]',
      '\tdefaultBranch = main',
      '[core]',
      '\teditor = nvim',
      '\tpager = delta',
      '\tautocrlf = input',
      '[pull]',
      '\trebase = true',
      '[push]',
      '\tautoSetupRemote = true',
      '[alias]',
      '\tco = checkout',
      '\tst = status -sb',
      "\tlg = log --graph --pretty=format:'%C(yellow)%h%Creset %s %C(dim)(%cr) <%an>%Creset'",
      '\tundo = reset --soft HEAD~1',
      ...(signing ? ['[gpg]', '\tformat = ssh', '[commit]', '\tgpgsign = true'] : []),
      '[merge]',
      '\tconflictstyle = zdiff3',
    ].join('\n') + '\n'
  )
}

const TMUX_CONF = `set -g default-terminal "tmux-256color"
set -ga terminal-overrides ",*256col*:Tc"
set -g mouse on
set -g base-index 1
setw -g pane-base-index 1
set -g history-limit 50000
set -g prefix C-a
unbind C-b
bind C-a send-prefix
bind | split-window -h -c "#{pane_current_path}"
bind - split-window -v -c "#{pane_current_path}"
set -g status-style bg=default,fg=colour244
`

function nvimInit(withLsp: boolean): string {
  const lsp = withLsp
    ? `
-- LSP
local lspconfig = require("lspconfig")
lspconfig.ts_ls.setup({})
lspconfig.rust_analyzer.setup({
  settings = { ["rust-analyzer"] = { check = { command = "clippy" } } },
})
lspconfig.pyright.setup({})
`
    : ''
  return `-- ~/.config/nvim/init.lua
vim.g.mapleader = " "
vim.opt.number = true
vim.opt.relativenumber = true
vim.opt.expandtab = true
vim.opt.shiftwidth = 2
vim.opt.tabstop = 2
vim.opt.termguicolors = true
vim.opt.clipboard = "unnamedplus"
vim.opt.undofile = true

vim.keymap.set("n", "<leader>w", "<cmd>write<cr>", { desc = "Save" })
vim.keymap.set("n", "<leader>ff", "<cmd>Telescope find_files<cr>")
vim.keymap.set("n", "<leader>fg", "<cmd>Telescope live_grep<cr>")
${lsp}`
}

const STARSHIP_TOML = `# ~/.config/starship.toml
add_newline = false
format = "$directory$git_branch$git_status$nodejs$rust$python$cmd_duration$line_break$character"

[character]
success_symbol = "[❯](bold green)"
error_symbol = "[❯](bold red)"

[git_branch]
symbol = " "

[cmd_duration]
min_time = 2_000
`

function vscodeSettings(fontSize: number): string {
  return (
    JSON.stringify(
      {
        'editor.fontFamily': "'JetBrains Mono', monospace",
        'editor.fontSize': fontSize,
        'editor.formatOnSave': true,
        'editor.defaultFormatter': 'esbenp.prettier-vscode',
        'workbench.colorTheme': 'GitHub Dark Dimmed',
        'files.trimTrailingWhitespace': true,
        'terminal.integrated.defaultProfile.linux': 'bash',
        '[rust]': { 'editor.defaultFormatter': 'rust-lang.rust-analyzer' },
      },
      null,
      2,
    ) + '\n'
  )
}

const SSH_CONFIG = `Host github.com
  HostName github.com
  User git
  IdentityFile ~/.ssh/id_ed25519
  IdentitiesOnly yes

Host homelab
  HostName 192.168.1.20
  User sam
  ForwardAgent no
`

const PROFILE = `# ~/.profile: executed by the command interpreter for login shells.
if [ -n "$BASH_VERSION" ]; then
    if [ -f "$HOME/.bashrc" ]; then
        . "$HOME/.bashrc"
    fi
fi
if [ -d "$HOME/.local/bin" ] ; then
    PATH="$HOME/.local/bin:$PATH"
fi
`

const GNOME_SETTINGS = `[org/gnome/desktop/interface]
color-scheme='prefer-dark'
gtk-theme='Yaru-dark'
monospace-font-name='JetBrains Mono 11'
enable-hot-corners=false

[org/gnome/desktop/peripherals/touchpad]
tap-to-click=true
natural-scroll=true

[org/gnome/shell]
favorite-apps=['firefox_firefox.desktop', 'code_code.desktop', 'org.gnome.Terminal.desktop']
`

const FONT_PATH = '~/.local/share/fonts/JetBrainsMono-Regular.ttf'

type FileMap = Record<string, string>

interface DemoSnapshotSeed {
  id: string
  machine: 'workstation' | 'laptop'
  agoMs: number
  message: string
  tags: string[]
  packages: PkgSeed[]
  files: FileMap
}

function workstationFiles(variant: 'base' | 'rust' | 'node22'): FileMap {
  const files: FileMap = {
    '~/.bashrc': bashrc(variant),
    '~/.profile': PROFILE,
    '~/.gitconfig': gitconfig('sam@example.dev', variant !== 'base'),
    '~/.tmux.conf': TMUX_CONF,
    '~/.config/nvim/init.lua': nvimInit(variant !== 'base'),
    '~/.config/Code/User/settings.json': vscodeSettings(variant === 'node22' ? 15 : 14),
    '~/.ssh/config': SSH_CONFIG,
    '~/.config/dconf/user.ini': GNOME_SETTINGS,
    [FONT_PATH]: '',
  }
  if (variant !== 'base') files['~/.config/starship.toml'] = STARSHIP_TOML
  return files
}

function laptopFiles(later: boolean): FileMap {
  const files: FileMap = {
    '~/.bashrc': bashrc('laptop'),
    '~/.profile': PROFILE,
    '~/.gitconfig': gitconfig('sam@example.dev', false),
    '~/.config/nvim/init.lua': nvimInit(later),
    '~/.ssh/config': SSH_CONFIG,
    '~/.config/starship.toml': STARSHIP_TOML,
  }
  if (later) files['~/.tmux.conf'] = TMUX_CONF
  return files
}

function bump(pkgs: PkgSeed[], changes: Record<string, string>): PkgSeed[] {
  return pkgs.map((p) => (changes[p[1]] ? [p[0], p[1], changes[p[1]], p[3]] : p))
}

const SNAPSHOT_SEEDS: DemoSnapshotSeed[] = [
  {
    id: 'c41d7e2a9b03',
    machine: 'workstation',
    agoMs: 2 * HOUR + 14 * MINUTE,
    message: 'Before upgrading to Node 22 LTS',
    tags: ['pre-upgrade', 'node'],
    packages: bump([...WORKSTATION_PACKAGES, ...RUST_EXTRAS], { typescript: '5.7.2', ruff: '0.8.3', code: '1.96.0' }),
    files: workstationFiles('node22'),
  },
  {
    id: '8e2f05b6c1d9',
    machine: 'laptop',
    agoMs: 26 * HOUR,
    message: 'Laptop: travel setup',
    tags: ['laptop'],
    packages: LAPTOP_PACKAGES,
    files: laptopFiles(true),
  },
  {
    id: '3b9a6f14e7c2',
    machine: 'workstation',
    agoMs: 2 * DAY + 5 * HOUR,
    message: 'Added Rust toolchain and starship prompt',
    tags: ['rust'],
    packages: [...WORKSTATION_PACKAGES, ...RUST_EXTRAS],
    files: workstationFiles('rust'),
  },
  {
    id: 'f07c2d8a5e41',
    machine: 'workstation',
    agoMs: 6 * DAY + 3 * HOUR,
    message: 'Weekly auto snapshot',
    tags: ['auto'],
    packages: WORKSTATION_PACKAGES.filter((p) => p[1] !== 'cargo-watch'),
    files: workstationFiles('base'),
  },
  {
    id: '19d4b7a0c6f8',
    machine: 'laptop',
    agoMs: 12 * DAY,
    message: 'Initial laptop capture',
    tags: ['initial'],
    packages: LAPTOP_PACKAGES.filter((p) => p[1] !== 'jupyterlab' && p[1] !== 'serve'),
    files: laptopFiles(false),
  },
]

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function byteLength(s: string): number {
  return new TextEncoder().encode(s).length
}

function fileSize(path: string, content: string): number {
  return path === FONT_PATH ? 273_900 : byteLength(content)
}

/** Small deterministic hash so file hashes look real and stay stable. */
function fakeHash(input: string): string {
  let h1 = 0x811c9dc5
  let h2 = 0x01000193
  for (let i = 0; i < input.length; i++) {
    const c = input.charCodeAt(i)
    h1 = Math.imul(h1 ^ c, 16777619)
    h2 = Math.imul(h2 + c, 2246822507)
  }
  let out = ''
  for (let i = 0; i < 8; i++) {
    h1 = Math.imul(h1 ^ (h1 >>> 13), 3266489909) ^ h2
    out += (h1 >>> 0).toString(16).padStart(8, '0')
  }
  return out
}

function mimeFor(path: string): string {
  if (path.endsWith('.json')) return 'application/json'
  if (path.endsWith('.toml')) return 'application/toml'
  if (path.endsWith('.lua')) return 'text/x-lua'
  if (path.endsWith('.ttf')) return 'font/ttf'
  return 'text/plain'
}

function randomId(len = 12): string {
  let out = ''
  for (let i = 0; i < len; i++) out += Math.floor(Math.random() * 16).toString(16)
  return out
}

function delay(ms: number) {
  return new Promise<void>((resolve) => setTimeout(resolve, ms))
}

function pkgKey(p: { manager: string; name: string }) {
  return `${p.manager}:${p.name}`
}

/** Builds the bash script the daemon would return for missing packages. */
export function buildInstallScript(
  packages: Array<{ manager: string; name: string; version: string }>,
  snapshotId: string,
): string {
  const lines = [
    '#!/usr/bin/env bash',
    `# Generated by uds for snapshot ${snapshotId}`,
    '# Installs packages from the snapshot that are missing on this machine.',
    'set -euo pipefail',
    '',
  ]
  if (packages.length === 0) {
    lines.push('echo "Nothing to install: every package from the snapshot is already present."')
    return lines.join('\n') + '\n'
  }
  const byManager = new Map<string, Array<{ name: string; version: string }>>()
  for (const p of packages) {
    const list = byManager.get(p.manager) ?? []
    list.push(p)
    byManager.set(p.manager, list)
  }
  byManager.forEach((list, manager) => {
    lines.push(`# ${manager} (${list.length})`)
    const names = list.map((p) => p.name).join(' ')
    switch (manager) {
      case 'apt':
        lines.push(`sudo apt-get update && sudo apt-get install -y ${names}`)
        break
      case 'snap':
        list.forEach((p) => lines.push(`sudo snap install ${p.name}`))
        break
      case 'flatpak':
        lines.push(`flatpak install -y flathub ${names}`)
        break
      case 'npm':
        lines.push(`npm install -g ${list.map((p) => `${p.name}@${p.version}`).join(' ')}`)
        break
      case 'pip':
        list.forEach((p) => lines.push(`pipx install '${p.name}==${p.version}'`))
        break
      case 'cargo':
        list.forEach((p) => lines.push(`cargo install ${p.name} --version ${p.version}`))
        break
      case 'yum':
        lines.push(`sudo dnf install -y ${names}`)
        break
      case 'pacman':
        lines.push(`sudo pacman -S --needed ${names}`)
        break
      case 'brew':
        lines.push(`brew install ${names}`)
        break
      default:
        lines.push(`# install manually with ${manager}: ${names}`)
    }
    lines.push('')
  })
  lines.push('echo "Done."')
  return lines.join('\n') + '\n'
}

function cloneJson<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T
}

function isPlainObject(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v)
}

export function deepMerge<T>(base: T, patch: DeepPartial<T> | undefined): T {
  if (patch === undefined) return base
  if (!isPlainObject(base) || !isPlainObject(patch)) return patch as T
  const out: Record<string, unknown> = { ...base }
  for (const [k, v] of Object.entries(patch)) {
    if (v === undefined) continue
    out[k] = isPlainObject(v) && isPlainObject(out[k]) ? deepMerge(out[k], v as DeepPartial<unknown>) : v
  }
  return out as T
}

function defaultSettings(): UdsSettings {
  return {
    general: {
      machine_name: 'atlas-workstation',
      default_snapshot_message: 'Snapshot on ${date}',
      auto_snapshot_frequency: '24hr',
      enable_notifications: true,
      theme: 'auto',
    },
    sync: {
      git_remote_url: 'git@github.com:sam-rivera/os-soul-snapshots.git',
      auto_sync_enabled: true,
      sync_on_package_install: false,
      sync_on_config_change: true,
      conflict_resolution: 'manual',
      git_credentials: { type: 'ssh', ssh_key_path: '~/.ssh/id_ed25519' },
    },
    tracking: {
      tracked_directories: ['~/.config/nvim', '~/.config/Code/User', '~/.ssh/config', '~/.local/share/fonts'],
      udsignore_patterns: '*.log\n*.tmp\n.cache/\nnode_modules/\n~/.ssh/id_*\n',
      max_file_size_mb: 10,
      binary_file_handling: 'include',
    },
    vault: {
      status: 'locked',
      encryption_method: 'age (X25519 + ChaCha20-Poly1305)',
      tracked_secret_locations: ['~/.ssh', '~/.gnupg', '~/.aws/credentials'],
      auto_lock_after_minutes: 15,
    },
    advanced: {
      database_path: '~/.local/share/uds/uds.db',
      log_level: 'info',
    },
  }
}

// ---------------------------------------------------------------------------
// The demo backend
// ---------------------------------------------------------------------------

interface DemoSnapshotRecord {
  snapshot: Snapshot
  packages: Package[]
  files: FileMap
}

type Listener = (msg: WsMessage) => void

export class DemoBackend {
  readonly createdAt: number
  private records: DemoSnapshotRecord[]
  private machines: Machine[]
  private liveFiles: FileMap
  private activity: ActivityEvent[]
  private settings: UdsSettings
  private syncState: SyncStatus
  private vaultLocked = true
  private vaultSecrets: VaultSecret[]
  private vaultAudit: VaultAuditLog[]
  private restores = new Map<string, RestorePlan>()
  private listeners = new Set<Listener>()
  /** Delay multiplier for simulated long operations (0 in tests). */
  speed = 1

  constructor(now: number = Date.now()) {
    this.createdAt = now
    this.machines = [
      {
        id: DEMO_MACHINES.workstation,
        hostname: 'atlas-workstation',
        os: 'Ubuntu',
        os_version: '24.04.1 LTS',
        kernel_version: '6.8.0-49-generic',
        arch: 'x86_64',
        last_seen: new Date(now - 20_000).toISOString(),
        last_sync: new Date(now - 2 * HOUR).toISOString(),
        snapshot_count: 0,
        package_count: 0,
        sync_status: 'idle',
        ip_address: '192.168.1.42',
        is_current: true,
      },
      {
        id: DEMO_MACHINES.laptop,
        hostname: 'nomad-laptop',
        os: 'Fedora Linux',
        os_version: '41 (Workstation Edition)',
        kernel_version: '6.11.4-301.fc41.x86_64',
        arch: 'x86_64',
        last_seen: new Date(now - 26 * HOUR).toISOString(),
        last_sync: new Date(now - 26 * HOUR).toISOString(),
        snapshot_count: 0,
        package_count: 0,
        sync_status: 'idle',
        is_current: false,
      },
    ]
    this.records = SNAPSHOT_SEEDS.map((seed) => this.buildRecord(seed, now))
    this.liveFiles = { ...this.latestFor(DEMO_MACHINES.workstation)!.files }
    // A couple of local edits since the last snapshot, so restore plans show updates.
    this.liveFiles['~/.bashrc'] = this.liveFiles['~/.bashrc'] + "alias k='kubectl'\n"
    this.liveFiles['~/.config/Code/User/settings.json'] = vscodeSettings(16)
    this.refreshMachineCounts()
    this.settings = defaultSettings()
    this.syncState = {
      configured: true,
      remote_url: this.settings.sync.git_remote_url,
      last_sync: new Date(now - 2 * HOUR).toISOString(),
      state: 'idle',
      last_error: null,
      ahead: 0,
      behind: 0,
    }
    this.activity = this.seedActivity(now)
    this.vaultSecrets = this.seedSecrets(now)
    this.vaultAudit = [
      { id: 'aud-3', action: 'lock', timestamp: new Date(now - 3 * HOUR).toISOString(), user: 'sam' },
      {
        id: 'aud-2',
        action: 'add',
        secret_id: 'sec-aws',
        secret_name: 'AWS credentials',
        timestamp: new Date(now - 3 * HOUR - 4 * MINUTE).toISOString(),
        user: 'sam',
      },
      { id: 'aud-1', action: 'unlock', timestamp: new Date(now - 3 * HOUR - 6 * MINUTE).toISOString(), user: 'sam' },
    ]
  }

  // --- events -------------------------------------------------------------

  subscribe(listener: Listener): () => void {
    this.listeners.add(listener)
    return () => {
      this.listeners.delete(listener)
    }
  }

  emit(msg: WsMessage) {
    this.listeners.forEach((l) => l(msg))
  }

  private event<K extends WsMessage['type']>(type: K, data: Extract<WsMessage, { type: K }>['data']) {
    this.emit({ type, data, timestamp: new Date().toISOString() } as WsMessage)
  }

  private wait(ms: number) {
    return this.speed > 0 ? delay(ms * this.speed) : Promise.resolve()
  }

  // --- builders -----------------------------------------------------------

  private machineName(id: string) {
    return this.machines.find((m) => m.id === id)?.hostname ?? 'unknown'
  }

  private buildRecord(seed: DemoSnapshotSeed, now: number): DemoSnapshotRecord {
    const machineId = DEMO_MACHINES[seed.machine]
    const ts = new Date(now - seed.agoMs).toISOString()
    const packages: Package[] = seed.packages.map(([manager, name, version, description]) => ({
      name,
      version,
      manager,
      description,
      installed_at: ts,
      snapshot_id: seed.id,
      installation_type: 'manual',
      ...(manager === 'snap' ? { channel: 'latest/stable' } : {}),
      ...(manager === 'flatpak' ? { remote: 'flathub' } : {}),
      ...(manager === 'apt' ? { architecture: 'amd64' } : {}),
    }))
    return this.makeRecord(seed.id, machineId, ts, seed.message, seed.tags, packages, seed.files)
  }

  private makeRecord(
    id: string,
    machineId: string,
    timestamp: string,
    message: string | undefined,
    tags: string[],
    packages: Package[],
    files: FileMap,
  ): DemoSnapshotRecord {
    const byManager: Record<string, number> = {}
    packages.forEach((p) => (byManager[p.manager] = (byManager[p.manager] ?? 0) + 1))
    const size = Object.entries(files).reduce((sum, [p, c]) => sum + fileSize(p, c), 0) + packages.length * 180
    const snapshot: Snapshot = {
      id,
      timestamp,
      message,
      machine_id: machineId,
      machine_name: this.machineName(machineId),
      size,
      file_count: Object.keys(files).length,
      package_count: packages.length,
      status: 'completed',
      sync_status: 'synced',
      git_commit: fakeHash(id).slice(0, 7),
      tags,
      packages_by_manager: byManager,
      top_changed_files: [],
    }
    return { snapshot, packages, files }
  }

  /** Fills diff_summary/top_changed_files relative to the previous snapshot of the same machine. */
  private annotate() {
    const sorted = [...this.records].sort((a, b) => a.snapshot.timestamp.localeCompare(b.snapshot.timestamp))
    const lastByMachine = new Map<string, DemoSnapshotRecord>()
    for (const rec of sorted) {
      const prev = lastByMachine.get(rec.snapshot.machine_id)
      if (prev) {
        const diff = this.computeDiff(prev, rec)
        rec.snapshot.diff_summary = {
          added_packages: diff.added_packages.length,
          removed_packages: diff.removed_packages.length,
          modified_files: diff.modified_files.length + diff.added_files.length,
        }
        rec.snapshot.top_changed_files = [
          ...diff.modified_files.map((f) => f.path),
          ...diff.added_files.map((f) => f.path),
        ].slice(0, 5)
      } else {
        rec.snapshot.diff_summary = undefined
        rec.snapshot.top_changed_files = Object.keys(rec.files).slice(0, 3)
      }
      lastByMachine.set(rec.snapshot.machine_id, rec)
    }
  }

  private refreshMachineCounts() {
    this.annotate()
    for (const m of this.machines) {
      m.snapshot_count = this.records.filter((r) => r.snapshot.machine_id === m.id).length
      m.package_count = this.latestFor(m.id)?.packages.length ?? 0
    }
  }

  private latestFor(machineId: string): DemoSnapshotRecord | undefined {
    return this.records
      .filter((r) => r.snapshot.machine_id === machineId)
      .sort((a, b) => b.snapshot.timestamp.localeCompare(a.snapshot.timestamp))[0]
  }

  private record(id: string): DemoSnapshotRecord {
    const rec = this.records.find((r) => r.snapshot.id === id)
    if (!rec) throw new Error(`snapshot ${id} not found`)
    return rec
  }

  private seedActivity(now: number): ActivityEvent[] {
    const events: ActivityEvent[] = []
    for (const r of this.records) {
      const t = new Date(r.snapshot.timestamp).getTime()
      events.push({
        id: `act-cap-${r.snapshot.id}`,
        type: 'capture',
        timestamp: r.snapshot.timestamp,
        duration: 8 + (r.packages.length % 7) * 1.3,
        status: 'completed',
        message: `Captured "${r.snapshot.message}" on ${r.snapshot.machine_name}`,
        snapshot_id: r.snapshot.id,
      })
      events.push({
        id: `act-push-${r.snapshot.id}`,
        type: 'push',
        timestamp: new Date(t + 40_000).toISOString(),
        duration: 2.4,
        status: 'completed',
        message: `Pushed ${r.snapshot.git_commit} to origin/main`,
        snapshot_id: r.snapshot.id,
      })
    }
    events.push(
      {
        id: 'act-pull-1',
        type: 'pull',
        timestamp: new Date(now - 2 * HOUR).toISOString(),
        duration: 1.8,
        status: 'completed',
        message: 'Pulled 1 snapshot from nomad-laptop',
      },
      {
        id: 'act-sync-fail',
        type: 'sync',
        timestamp: new Date(now - 4 * DAY).toISOString(),
        duration: 30,
        status: 'failed',
        message: 'Sync failed: could not resolve host github.com (offline)',
      },
      {
        id: 'act-restore-1',
        type: 'restore',
        timestamp: new Date(now - 11 * DAY).toISOString(),
        duration: 12.6,
        status: 'completed',
        message: 'Restored 6 dotfiles on nomad-laptop from 19d4b7a0c6f8',
        snapshot_id: '19d4b7a0c6f8',
      },
    )
    return events.sort((a, b) => b.timestamp.localeCompare(a.timestamp))
  }

  private seedSecrets(now: number): VaultSecret[] {
    const iso = (ago: number) => new Date(now - ago).toISOString()
    return [
      {
        id: 'sec-ssh-ed25519',
        name: 'GitHub SSH key',
        category: 'ssh_key',
        created_at: iso(40 * DAY),
        updated_at: iso(40 * DAY),
        metadata: {
          fingerprint: 'SHA256:q8Xz1V3n9aKcT2rWm4bLp7YhF0eJd6sUo5NgCiR3tE8',
          key_type: 'ed25519',
          email: 'sam@example.dev',
          file_path: '~/.ssh/id_ed25519',
          status: 'active',
        },
      },
      {
        id: 'sec-ssh-homelab',
        name: 'Homelab RSA key',
        category: 'ssh_key',
        created_at: iso(200 * DAY),
        updated_at: iso(90 * DAY),
        metadata: {
          fingerprint: 'SHA256:Zk3P0yQw8rTn1vXb5LmA9sHc2dEf4gJu7iKo6NpRqS1',
          key_type: 'rsa-4096',
          file_path: '~/.ssh/homelab_rsa',
          status: 'active',
        },
      },
      {
        id: 'sec-gpg',
        name: 'Signing GPG key',
        category: 'gpg_key',
        created_at: iso(120 * DAY),
        updated_at: iso(120 * DAY),
        metadata: {
          fingerprint: '4F2A 9C1E 7B3D 0A58 E6C2  91F4 D07B 3A6E 2C8F 5B19',
          key_type: 'ed25519',
          email: 'sam@example.dev',
          file_path: '~/.gnupg/private-keys-v1.d/4F2A9C1E.key',
          status: 'active',
        },
      },
      {
        id: 'sec-aws',
        name: 'AWS credentials',
        category: 'cloud_credential',
        created_at: iso(3 * HOUR),
        updated_at: iso(3 * HOUR),
        metadata: { provider: 'aws', account_id: '••••••••4821', file_path: '~/.aws/credentials', status: 'needs_refresh' },
      },
      {
        id: 'sec-gh-cli',
        name: 'GitHub CLI token',
        category: 'custom',
        created_at: iso(15 * DAY),
        updated_at: iso(15 * DAY),
        metadata: { provider: 'github', file_path: '~/.config/gh/hosts.yml', status: 'active' },
      },
    ]
  }

  private audit_(action: VaultAuditLog['action'], secret?: { id: string; name: string }) {
    this.vaultAudit.unshift({
      id: `aud-${randomId(6)}`,
      action,
      secret_id: secret?.id,
      secret_name: secret?.name,
      timestamp: new Date().toISOString(),
      user: 'demo',
    })
  }

  // --- reads --------------------------------------------------------------

  health(): HealthInfo {
    return { status: 'healthy', version: '3.0.0-demo', hostname: 'atlas-workstation', machine_id: DEMO_MACHINES.workstation }
  }

  status(): Status {
    return {
      version: '3.0.0-demo',
      uptime: Math.round((Date.now() - this.createdAt) / 1000) + 3 * 86_400 + 4_211,
      last_sync: this.syncState.last_sync,
      sync_status: this.syncState.state,
      total_snapshots: this.records.length,
      hostname: 'atlas-workstation',
      vault_status: this.vaultLocked ? 'locked' : 'unlocked',
      total_files: this.latestFor(DEMO_MACHINES.workstation)?.snapshot.file_count ?? 0,
      machine_id: DEMO_MACHINES.workstation,
      watching: 12,
    }
  }

  metrics(): DashboardMetrics {
    const now = Date.now()
    const startOfDay = new Date()
    startOfDay.setHours(0, 0, 0, 0)
    const latest = this.latestFor(DEMO_MACHINES.workstation)
    return {
      total_snapshots: this.records.length,
      snapshots_today: this.records.filter((r) => new Date(r.snapshot.timestamp) >= startOfDay).length,
      snapshots_this_week: this.records.filter((r) => now - new Date(r.snapshot.timestamp).getTime() < 7 * DAY).length,
      total_files: latest?.snapshot.file_count ?? 0,
      total_packages: latest?.packages.length ?? 0,
      storage_used: this.records.reduce((n, r) => n + r.snapshot.size, 0) + 41_380_000,
      sync_health: this.syncState.state === 'error' ? 40 : 96,
    }
  }

  getActivity(limit = 20): ActivityEvent[] {
    return this.activity.slice(0, limit)
  }

  charts(range: ChartRange = '7d'): ChartData[] {
    const days = range === '90d' ? 90 : range === '30d' ? 30 : 7
    const out: ChartData[] = []
    const today = new Date()
    today.setHours(0, 0, 0, 0)
    for (let i = days - 1; i >= 0; i--) {
      const day = new Date(today.getTime() - i * DAY)
      const next = day.getTime() + DAY
      const recs = this.records.filter((r) => {
        const t = new Date(r.snapshot.timestamp).getTime()
        return t >= day.getTime() && t < next
      })
      // deterministic background activity so longer ranges are not empty
      const background = recs.length === 0 && (day.getDate() * 7 + day.getMonth()) % 5 === 0 ? 1 : 0
      out.push({
        date: day.toISOString().slice(0, 10),
        snapshots: recs.length + background,
        files: recs.reduce((n, r) => n + r.snapshot.file_count, 0) + background * 9,
        packages: recs.reduce((n, r) => n + r.snapshot.package_count, 0) + background * 28,
        size: recs.reduce((n, r) => n + r.snapshot.size, 0) + background * 310_000,
      })
    }
    return out
  }

  snapshots(machine?: string): Snapshot[] {
    return this.records
      .filter((r) => !machine || r.snapshot.machine_id === machine)
      .map((r) => r.snapshot)
      .sort((a, b) => b.timestamp.localeCompare(a.timestamp))
  }

  snapshot(id: string): Snapshot {
    return this.record(id).snapshot
  }

  private computeDiff(a: DemoSnapshotRecord, b: DemoSnapshotRecord): SnapshotComparison {
    const aPk = new Map(a.packages.map((p) => [pkgKey(p), p]))
    const bPk = new Map(b.packages.map((p) => [pkgKey(p), p]))
    const entry = (rec: DemoSnapshotRecord, path: string): FileEntry => ({
      path,
      size: fileSize(path, rec.files[path]),
      modified: rec.snapshot.timestamp,
      type: 'file',
      snapshot_id: rec.snapshot.id,
    })
    return {
      snapshot_a: a.snapshot,
      snapshot_b: b.snapshot,
      added_packages: b.packages.filter((p) => !aPk.has(pkgKey(p))),
      removed_packages: a.packages.filter((p) => !bPk.has(pkgKey(p))),
      modified_packages: b.packages
        .filter((p) => aPk.has(pkgKey(p)) && aPk.get(pkgKey(p))!.version !== p.version)
        .map((p) => ({ name: p.name, manager: p.manager, old_version: aPk.get(pkgKey(p))!.version, new_version: p.version })),
      added_files: Object.keys(b.files).filter((p) => !(p in a.files)).map((p) => entry(b, p)),
      removed_files: Object.keys(a.files).filter((p) => !(p in b.files)).map((p) => entry(a, p)),
      modified_files: Object.keys(b.files)
        .filter((p) => p in a.files && a.files[p] !== b.files[p])
        .map((p) => ({
          path: p,
          old_size: fileSize(p, a.files[p]),
          new_size: fileSize(p, b.files[p]),
          old_modified: a.snapshot.timestamp,
          new_modified: b.snapshot.timestamp,
        })),
    }
  }

  diff(a: string, b: string): SnapshotComparison {
    return this.computeDiff(this.record(a), this.record(b))
  }

  fileTree(id: string): FileTreeNode[] {
    const rec = this.record(id)
    const root: FileTreeNode = { name: '~', path: '~', type: 'directory', children: [], snapshot_id: id }
    for (const path of Object.keys(rec.files).sort()) {
      const parts = path.split('/').slice(1)
      let node = root
      parts.forEach((part, i) => {
        const childPath = `${node.path}/${part}`
        const isFile = i === parts.length - 1
        let child = node.children!.find((c) => c.name === part)
        if (!child) {
          child = isFile
            ? {
                name: part,
                path: childPath,
                type: 'file',
                size: fileSize(path, rec.files[path]),
                modified: rec.snapshot.timestamp,
                snapshot_id: id,
              }
            : { name: part, path: childPath, type: 'directory', children: [], snapshot_id: id }
          node.children!.push(child)
        }
        node = child
      })
    }
    const count = (n: FileTreeNode): number => {
      if (n.type === 'file') return 1
      n.children!.sort((x, y) => (x.type === y.type ? x.name.localeCompare(y.name) : x.type === 'directory' ? -1 : 1))
      n.file_count = n.children!.reduce((s, c) => s + count(c), 0)
      return n.file_count
    }
    count(root)
    return [root]
  }

  private contentOf(path: string, content: string | undefined, modified: string): FileContent {
    if (content === undefined) throw new Error(`${path} is not tracked here`)
    const binary = path === FONT_PATH
    return {
      path,
      content: binary ? '' : content,
      size: fileSize(path, content),
      hash: fakeHash(path + content),
      mime_type: mimeFor(path),
      is_binary: binary,
      last_modified: modified,
      encoding: binary ? 'binary' : 'utf-8',
    }
  }

  fileContent(id: string, path: string): FileContent {
    const rec = this.record(id)
    return this.contentOf(path, rec.files[path], rec.snapshot.timestamp)
  }

  fileDownload(id: string, path: string): string {
    const c = this.fileContent(id, path)
    return c.is_binary ? '(demo mode: binary content is not included in the sample data)\n' : c.content
  }

  fileHistory(id: string, path: string): GitFileHistory[] {
    const rec = this.record(id)
    const sameMachine = this.records
      .filter((r) => r.snapshot.machine_id === rec.snapshot.machine_id)
      .sort((a, b) => a.snapshot.timestamp.localeCompare(b.snapshot.timestamp))
    const out: GitFileHistory[] = []
    let prev: string | undefined
    for (const r of sameMachine) {
      const cur = r.files[path]
      if (cur !== prev) {
        out.push({
          commit: r.snapshot.id,
          author: `uds@${r.snapshot.machine_name}`,
          date: r.snapshot.timestamp,
          message: r.snapshot.message ?? 'snapshot',
          changes: prev === undefined ? 'added' : cur === undefined ? 'deleted' : 'modified',
        })
      }
      prev = cur
    }
    return out.reverse()
  }

  liveFile(path: string): FileContent {
    return this.contentOf(path, this.liveFiles[path], new Date(this.createdAt - 25 * MINUTE).toISOString())
  }

  writeLiveFile(path: string, content: string): null {
    if (!(path in this.liveFiles)) throw new Error(`${path} is not a tracked path`)
    this.liveFiles[path] = content
    this.event('file_changed', { path, change_type: 'modified' })
    return null
  }

  restoreFiles(req: FilesRestoreRequest): FilesRestoreResult {
    const rec = this.record(req.snapshot_id)
    const restored: string[] = []
    for (const path of req.paths) {
      if (!(path in rec.files)) throw new Error(`${path} is not in snapshot ${req.snapshot_id}`)
      const existed = path in this.liveFiles
      this.liveFiles[path] = rec.files[path]
      restored.push(path)
      this.event('file_changed', { path, change_type: existed ? 'modified' : 'created' })
    }
    const backup_dir =
      req.create_backups === false
        ? null
        : `~/.local/share/uds/backups/${new Date().toISOString().replace(/[:.]/g, '-')}`
    return { restored, backup_dir }
  }

  packages(opts: { snapshot_id?: string; manager?: string; search?: string } = {}): Package[] {
    const rec = opts.snapshot_id ? this.record(opts.snapshot_id) : this.latestFor(DEMO_MACHINES.workstation)
    const q = opts.search?.toLowerCase()
    return (rec?.packages ?? []).filter(
      (p) =>
        (!opts.manager || p.manager === opts.manager) &&
        (!q || p.name.toLowerCase().includes(q) || !!p.description?.toLowerCase().includes(q)),
    )
  }

  packageStats(): PackageStats {
    const current = this.latestFor(DEMO_MACHINES.workstation)?.packages ?? []
    const by_manager: Record<string, number> = {}
    current.forEach((p) => (by_manager[p.manager] = (by_manager[p.manager] ?? 0) + 1))
    const counts = new Map<string, { count: number; managers: Set<string> }>()
    for (const m of this.machines) {
      for (const p of this.latestFor(m.id)?.packages ?? []) {
        const e = counts.get(p.name) ?? { count: 0, managers: new Set<string>() }
        e.count++
        e.managers.add(p.manager)
        counts.set(p.name, e)
      }
    }
    const most_common = Array.from(counts.entries())
      .sort((a, b) => b[1].count - a[1].count || a[0].localeCompare(b[0]))
      .slice(0, 8)
      .map(([name, e]) => ({ name, count: e.count, managers: Array.from(e.managers) }))
    const growth_over_time = this.snapshots(DEMO_MACHINES.workstation)
      .slice()
      .reverse()
      .flatMap((s) =>
        Object.entries(s.packages_by_manager).map(([manager, count]) => ({ date: s.timestamp.slice(0, 10), count, manager })),
      )
    return { total_packages: current.length, by_manager, most_common, growth_over_time }
  }

  packageDetail(manager: string, name: string): PackageDetail {
    const pkg =
      this.packages().find((p) => p.manager === manager && p.name === name) ??
      this.records.flatMap((r) => r.packages).find((p) => p.manager === manager && p.name === name)
    if (!pkg) throw new Error(`package ${manager}/${name} not found`)
    const version_history = this.records
      .slice()
      .sort((a, b) => a.snapshot.timestamp.localeCompare(b.snapshot.timestamp))
      .flatMap((r) => {
        const p = r.packages.find((x) => x.manager === manager && x.name === name)
        return p ? [{ version: p.version, snapshot_id: r.snapshot.id, timestamp: r.snapshot.timestamp }] : []
      })
    const site: Record<string, string> = {
      npm: `https://www.npmjs.com/package/${name}`,
      pip: `https://pypi.org/project/${name}/`,
      cargo: `https://crates.io/crates/${name}`,
      snap: `https://snapcraft.io/${name}`,
      flatpak: `https://flathub.org/apps/${name}`,
      apt: `https://packages.ubuntu.com/noble/${name}`,
    }
    return { ...pkg, version_history, external_links: { package_site: site[manager] } }
  }

  machinesList(): Machine[] {
    return this.machines.map((m) => ({ ...m }))
  }

  currentMachine(): Machine {
    return { ...this.machines[0] }
  }

  machineSnapshots(id: string): Snapshot[] {
    return this.snapshots(id)
  }

  machinePackages(id: string): Package[] {
    const other = this.machines.find((m) => m.id !== id)
    const otherNames = new Set((other ? this.latestFor(other.id)?.packages ?? [] : []).map((p) => p.name))
    return (this.latestFor(id)?.packages ?? []).map((p) => ({ ...p, is_unique_to_machine: !otherNames.has(p.name) }))
  }

  compareMachines(a: string, b: string): MachineComparison {
    const ma = this.machines.find((m) => m.id === a)
    const mb = this.machines.find((m) => m.id === b)
    if (!ma || !mb) throw new Error('machine not found')
    const pa = this.latestFor(a)?.packages ?? []
    const pb = this.latestFor(b)?.packages ?? []
    const na = new Map(pa.map((p) => [p.name, p]))
    const nb = new Map(pb.map((p) => [p.name, p]))
    return {
      machine_a: { ...ma },
      machine_b: { ...mb },
      only_in_a: pa.filter((p) => !nb.has(p.name)),
      only_in_b: pb.filter((p) => !na.has(p.name)),
      version_differences: pa
        .filter((p) => nb.has(p.name) && nb.get(p.name)!.version !== p.version)
        .map((p) => ({ name: p.name, manager: p.manager, version_a: p.version, version_b: nb.get(p.name)!.version })),
      common_count: pa.filter((p) => nb.has(p.name)).length,
    }
  }

  syncStatus(): SyncStatus {
    return { ...this.syncState }
  }

  getSettings(): UdsSettings {
    const s = cloneJson(this.settings)
    delete s.sync.git_credentials.https_token
    s.vault.status = this.vaultLocked ? 'locked' : 'unlocked'
    return s
  }

  vaultStatus(): VaultStatusResponse {
    return {
      initialized: true,
      is_locked: this.vaultLocked,
      last_backup: this.syncState.last_sync,
      auto_lock_after_minutes: this.settings.vault.auto_lock_after_minutes,
      encryption_method: this.settings.vault.encryption_method,
    }
  }

  secrets(): VaultSecret[] {
    return this.vaultSecrets.map((s) => ({ ...s, metadata: { ...s.metadata } }))
  }

  audit(): VaultAuditLog[] {
    return [...this.vaultAudit]
  }

  getRestore(opId: string): RestorePlan {
    const plan = this.restores.get(opId)
    if (!plan) throw new Error(`restore operation ${opId} not found`)
    return plan
  }

  restoreScript(opId: string): string {
    return this.getRestore(opId).script
  }

  // --- writes -------------------------------------------------------------

  async createSnapshot(opts: { message?: string; tags?: string[] } = {}): Promise<Snapshot> {
    this.event('snapshot_started', {})
    const stages: Array<[number, string]> = [
      [10, 'Scanning package managers'],
      [35, 'Capturing apt, snap, npm, pip and cargo packages'],
      [60, 'Copying tracked dotfiles'],
      [80, 'Exporting desktop settings'],
      [95, 'Committing snapshot to git'],
    ]
    for (const [progress, stage] of stages) {
      await this.wait(350)
      this.event('snapshot_progress', { progress, stage })
    }
    await this.wait(250)
    const latest = this.latestFor(DEMO_MACHINES.workstation)!
    const id = randomId()
    const rec = this.makeRecord(
      id,
      DEMO_MACHINES.workstation,
      new Date().toISOString(),
      opts.message?.trim() || `Snapshot on ${new Date().toLocaleDateString()}`,
      opts.tags ?? [],
      latest.packages.map((p) => ({ ...p, snapshot_id: id })),
      { ...this.liveFiles },
    )
    rec.snapshot.sync_status = 'pending'
    this.records.push(rec)
    this.refreshMachineCounts()
    this.activity.unshift({
      id: `act-cap-${id}`,
      type: 'capture',
      timestamp: rec.snapshot.timestamp,
      duration: 2.1,
      status: 'completed',
      message: `Captured "${rec.snapshot.message}" on atlas-workstation`,
      snapshot_id: id,
    })
    this.syncState.ahead += 1
    this.event('snapshot_completed', { snapshot: rec.snapshot })
    return rec.snapshot
  }

  deleteSnapshot(id: string): null {
    this.record(id)
    this.records = this.records.filter((r) => r.snapshot.id !== id)
    this.refreshMachineCounts()
    return null
  }

  async triggerSync(): Promise<SyncResult> {
    this.syncState.state = 'syncing'
    this.event('sync_started', {})
    const stages: Array<[number, string]> = [
      [20, 'Fetching origin'],
      [55, 'Rebasing local snapshots'],
      [85, 'Pushing to origin/main'],
    ]
    for (const [progress, stage] of stages) {
      await this.wait(400)
      this.event('sync_progress', { progress, stage })
    }
    await this.wait(250)
    const pushed = this.syncState.ahead > 0
    this.records.forEach((r) => (r.snapshot.sync_status = 'synced'))
    const now = new Date().toISOString()
    this.syncState = { ...this.syncState, state: 'idle', ahead: 0, behind: 0, last_sync: now, last_error: null }
    this.machines[0].last_sync = now
    this.machines[0].last_seen = now
    const result: SyncResult = {
      pushed,
      pulled: true,
      commit: randomId(7),
      machines: this.machines.length,
      message: pushed ? 'Pushed local snapshots; nothing new to pull' : 'Already up to date',
    }
    this.activity.unshift({
      id: `act-sync-${randomId(6)}`,
      type: 'sync',
      timestamp: now,
      duration: 1.6,
      status: 'completed',
      message: result.message,
    })
    this.event('sync_completed', { result })
    return result
  }

  testSync(remote_url: string): SyncTestResult {
    if (!/^(git@|https:\/\/|ssh:\/\/)/.test(remote_url)) {
      return { ok: false, message: 'Remote URL must start with git@, https:// or ssh://' }
    }
    return { ok: true, message: `Demo: ${remote_url} looks reachable (git ls-remote is simulated)` }
  }

  private makePlan(req: RestoreRequest, id: string): RestorePlan {
    const rec = this.record(req.snapshot_id)
    const files =
      req.restore_files !== false
        ? Object.entries(rec.files).map(([path, content]) => ({
            path,
            action: (!(path in this.liveFiles)
              ? 'create'
              : this.liveFiles[path] === content
                ? 'unchanged'
                : 'update') as RestorePlan['files'][number]['action'],
            size: fileSize(path, content),
          }))
        : []
    const installed = new Set((this.latestFor(DEMO_MACHINES.workstation)?.packages ?? []).map(pkgKey))
    const packages =
      req.restore_packages !== false
        ? rec.packages
            .filter((p) => !installed.has(pkgKey(p)))
            .map((p) => ({ manager: p.manager, name: p.name, version: p.version }))
        : []
    return {
      id,
      snapshot_id: rec.snapshot.id,
      status: req.dry_run ? 'pending' : 'in_progress',
      progress: 0,
      started_at: new Date().toISOString(),
      dry_run: !!req.dry_run,
      files,
      packages,
      script: buildInstallScript(packages, rec.snapshot.id),
      backup_dir: null,
    }
  }

  async restore(req: RestoreRequest): Promise<RestorePlan> {
    const id = `op_${randomId(10)}`
    const plan = this.makePlan(req, id)
    if (req.dry_run) {
      this.restores.set(id, plan)
      return plan
    }
    this.event('restore_started', { operation_id: id, snapshot_id: req.snapshot_id })
    await this.wait(400)
    this.event('restore_progress', { progress: 40, stage: 'Backing up existing files' })
    await this.wait(400)
    this.event('restore_progress', { progress: 80, stage: 'Writing files' })
    const rec = this.record(req.snapshot_id)
    const toWrite = plan.files.filter((f) => f.action !== 'unchanged').map((f) => f.path)
    toWrite.forEach((p) => (this.liveFiles[p] = rec.files[p]))
    const done: RestorePlan = {
      ...plan,
      status: 'completed',
      progress: 100,
      completed_at: new Date().toISOString(),
      backup_dir: req.create_backups === false || toWrite.length === 0 ? null : `~/.local/share/uds/backups/restore-${id}`,
    }
    this.restores.set(id, done)
    this.activity.unshift({
      id: `act-${id}`,
      type: 'restore',
      timestamp: done.completed_at!,
      duration: 0.8,
      status: 'completed',
      message: `Restored ${toWrite.length} file(s) from ${req.snapshot_id}; ${plan.packages.length} package(s) left for the install script`,
      snapshot_id: req.snapshot_id,
    })
    this.event('restore_completed', { plan: done })
    return done
  }

  updateSettings(patch: DeepPartial<UdsSettings>): UdsSettings {
    this.settings = deepMerge(this.settings, patch)
    this.syncState.remote_url = this.settings.sync.git_remote_url
    this.syncState.configured = !!this.settings.sync.git_remote_url
    return this.getSettings()
  }

  resetSettings(): UdsSettings {
    this.settings = defaultSettings()
    return this.getSettings()
  }

  unlockVault(passphrase: string): VaultStatusResponse {
    if (!passphrase) throw new Error('passphrase is required')
    if (passphrase.length < 4) throw new Error('wrong passphrase')
    this.vaultLocked = false
    this.audit_('unlock')
    return this.vaultStatus()
  }

  lockVault(): VaultStatusResponse {
    this.vaultLocked = true
    this.audit_('lock')
    return this.vaultStatus()
  }

  addSecret(input: { name: string; category: VaultSecret['category']; file_path: string }): VaultSecret {
    if (this.vaultLocked) throw new Error('vault is locked')
    if (!input.file_path.trim()) throw new Error('file_path is required')
    const now = new Date().toISOString()
    const secret: VaultSecret = {
      id: `sec-${randomId(8)}`,
      name: input.name || input.file_path.split('/').pop() || 'secret',
      category: input.category,
      created_at: now,
      updated_at: now,
      metadata: {
        file_path: input.file_path,
        status: 'active',
        ...(input.category === 'ssh_key'
          ? {
              key_type: input.file_path.includes('ed25519') ? 'ed25519' : 'rsa',
              fingerprint: `SHA256:${fakeHash(input.file_path).slice(0, 43)}`,
            }
          : {}),
      },
    }
    this.vaultSecrets.push(secret)
    this.audit_('add', secret)
    return secret
  }

  deleteSecret(id: string): null {
    const s = this.vaultSecrets.find((x) => x.id === id)
    if (!s) throw new Error('secret not found')
    this.vaultSecrets = this.vaultSecrets.filter((x) => x.id !== id)
    this.audit_('remove', s)
    return null
  }

  restoreSecret(id: string): { path: string } {
    if (this.vaultLocked) throw new Error('vault is locked')
    const s = this.vaultSecrets.find((x) => x.id === id)
    if (!s) throw new Error('secret not found')
    this.audit_('export', s)
    return { path: s.metadata.file_path ?? `~/.local/share/uds/restored/${s.id}` }
  }

  /** Tracked paths used for simulated file_changed events. */
  trackedPaths(): string[] {
    return Object.keys(this.liveFiles).filter((p) => p !== FONT_PATH)
  }

  /**
   * Demo stand-in for the daemon's file watcher: appends a comment to a tracked
   * text file "on disk" and emits file_changed, so the live views have something real to show.
   */
  simulateEdit(path?: string): string {
    const candidates = this.trackedPaths().filter((p) => !p.endsWith('.json'))
    const target = path && candidates.includes(path) ? path : candidates[Math.floor(Math.random() * candidates.length)]
    const comment = target.endsWith('.lua') ? '--' : '#'
    const stamp = new Date().toISOString().slice(11, 16)
    const current = this.liveFiles[target] ?? ''
    this.writeLiveFile(target, `${current.replace(/\n?$/, '\n')}${comment} edited at ${stamp} UTC (simulated demo change)\n`)
    return target
  }
}

let demoInstance: DemoBackend | null = null

/** Singleton demo backend shared by the API client and the websocket hook. */
export function getDemoBackend(): DemoBackend {
  if (!demoInstance) demoInstance = new DemoBackend()
  return demoInstance
}

export function resetDemoBackend(now?: number): DemoBackend {
  demoInstance = new DemoBackend(now)
  return demoInstance
}
