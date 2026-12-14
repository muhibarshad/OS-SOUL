# UDS CLI - OS Soul Transporter Command Line Interface

A beautiful and intuitive command-line interface for managing Ubuntu system synchronization and restoration.

## 🚀 Installation

```bash
# Install from source
cargo install --path .

# Or build and run
cargo run -- --help
```

## 📋 Features

- **Beautiful Terminal Output**: Colored output, progress bars, and interactive prompts
- **Complete System Management**: Capture, sync, and restore your Ubuntu environment
- **Intuitive Commands**: Easy-to-remember command structure
- **Shell Completions**: Auto-completion for bash, zsh, fish, and PowerShell
- **Progress Tracking**: Real-time progress bars for long-running operations
- **Interactive Prompts**: User-friendly confirmation dialogs
- **Detailed Reporting**: Comprehensive tables and statistics

## 🎯 Quick Start

### 1. Initialize UDS

```bash
uds init --remote https://github.com/user/uds-soul.git
```

### 2. Capture Your System

```bash
# Capture everything
uds snap --message "Initial setup"

# Capture specific components
uds snap --packages --dotfiles --message "Development environment"
```

### 3. List Snapshots

```bash
# List all snapshots
uds list

# Detailed view
uds list --detailed

# Filter by date
uds list --date 2024-01-15
```

### 4. Restore from Snapshot

```bash
# Restore from latest snapshot
uds restore --latest

# Restore specific components
uds restore --snapshot-id abc123 --packages --dotfiles

# Selective restore with confirmation
uds restore --latest --selective
```

### 5. Sync with Remote

```bash
# Sync both ways
uds sync

# Pull only
uds sync --pull

# Push only
uds sync --push

# Force sync (skip conflicts)
uds sync --force
```

## 📖 Command Reference

### `uds init`
Initialize UDS on this machine.

```bash
uds init [OPTIONS]

Options:
  --remote <URL>     Remote repository URL for Git synchronization
  --non-interactive  Skip interactive prompts
```

### `uds snap`
Capture current system state.

```bash
uds snap [OPTIONS]

Options:
  -m, --message <TEXT>    Snapshot message/description
  --packages              Include packages in snapshot
  --dotfiles              Include dotfiles in snapshot
  --desktop               Include desktop settings in snapshot
  --vault                 Include encrypted vault in snapshot
  --name <NAME>           Custom snapshot name
```

### `uds restore`
Restore from snapshot.

```bash
uds restore [OPTIONS]

Options:
  --snapshot-id <ID>      Snapshot ID to restore from
  --latest                 Restore from latest snapshot
  --packages               Restore packages
  --dotfiles               Restore dotfiles
  --desktop                Restore desktop settings
  --vault                  Restore encrypted vault
  --overwrite              Overwrite existing files
  -y, --yes                Skip confirmation prompts
  --selective              Selective restore (specific items only)
```

### `uds sync`
Sync with remote repository.

```bash
uds sync [OPTIONS]

Options:
  --pull                   Pull changes from remote
  --push                   Push changes to remote
  --force                  Force sync (skip conflicts)
  --skip-packages          Skip package installation during sync
```

### `uds list`
List all snapshots.

```bash
uds list [OPTIONS]

Options:
  -d, --detailed          Show detailed information
  --date <YYYY-MM-DD>      Filter by date
  --limit <NUMBER>         Limit number of snapshots shown
```

### `uds diff`
Show differences between snapshots.

```bash
uds diff <SNAPSHOT1> <SNAPSHOT2> [OPTIONS]

Options:
  --detailed               Show detailed diff
  --output <FILE>          Export diff to file
```

### `uds status`
Show current system status.

```bash
uds status [OPTIONS]

Options:
  --git                    Show Git status
  --packages               Show package status
  --files                  Show file tracking status
```

### `uds daemon`
Manage UDS daemon.

```bash
uds daemon <COMMAND>

Commands:
  start    Start the daemon
  stop     Stop the daemon
  restart  Restart the daemon
  status   Show daemon status
  logs     Show daemon logs
```

### `uds ui`
Open web dashboard.

```bash
uds ui [OPTIONS]

Options:
  --port <PORT>    Dashboard port (default: 8080)
  --open           Open in browser automatically
```

### `uds vault`
Manage secrets vault.

```bash
uds vault <COMMAND>

Commands:
  init           Initialize vault
  capture        Capture secrets to vault
  restore        Restore secrets from vault
  status         Show vault status
  change-password Change vault password
```

### `uds track`
Track custom path.

```bash
uds track <PATH> [OPTIONS]

Options:
  -r, --recursive    Track recursively
  --tag <TAG>        Add tag for categorization
```

### `uds doctor`
Run system diagnostics.

```bash
uds doctor [OPTIONS]

Options:
  --fix               Fix issues automatically
  --component <NAME>  Check specific component
```

### `uds completions`
Generate shell completions.

```bash
uds completions <SHELL>

Shells:
  bash
  zsh
  fish
  powershell
```

## 🎨 Beautiful Output Examples

### Progress Bars
```
📸 Capturing System Snapshot
⠋ [████████████████████████████████████] 100% Capturing encrypted vault...
✅ Success Snapshot created successfully!
```

### Interactive Tables
```
┌─────────────┬─────────────────┐
│ Component   │ Items Captured  │
├─────────────┼─────────────────┤
│ packages    │ 245             │
│ dotfiles    │ 1,847           │
│ desktop     │ 1               │
│ vault       │ 12              │
└─────────────┴─────────────────┘
```

### Status Indicators
```
📊 Checking System Status
┌─────────────────┬─────────────────┐
│ Component        │ Status          │
├─────────────────┼─────────────────┤
│ Data directory   │ ✅ Exists       │
│ Git repository   │ ✅ Initialized  │
│ Snapshots        │ 3               │
└─────────────────┴─────────────────┘
```

## 🔧 Configuration

UDS CLI can be configured via:

1. **Command-line flags** (highest priority)
2. **Configuration file** (`~/.config/uds/config.toml`)
3. **Environment variables**
4. **Default values** (lowest priority)

### Example Configuration File

```toml
[general]
data_directory = "/home/user/.uds"
verbose = 1
dry_run = false

[sync]
auto_pull = true
auto_push = true
force_sync = false
skip_package_sync = false

[restore]
create_backups = true
overwrite_existing = false
require_confirmation = true

[vault]
encryption_algorithm = "age"
backup_enabled = true
```

## 🌟 Advanced Features

### Dry Run Mode
Test operations without making changes:

```bash
uds --dry-run snap --message "Test snapshot"
uds --dry-run restore --latest
```

### Verbose Output
Get detailed logging information:

```bash
uds -vv snap --message "Detailed capture"
uds -vvv sync --pull
```

### Shell Completions
Enable auto-completion:

```bash
# Bash
echo 'eval "$(uds completions bash)"' >> ~/.bashrc
source ~/.bashrc

# Zsh
echo 'eval "$(uds completions zsh)"' >> ~/.zshrc
source ~/.zshrc

# Fish
uds completions fish > ~/.config/fish/completions/uds.fish
```

### Selective Operations
Choose specific components:

```bash
# Capture only packages and dotfiles
uds snap --packages --dotfiles

# Restore only desktop settings
uds restore --latest --desktop

# Track specific directory with tag
uds track ~/.config/nvim --recursive --tag "editor"
```

## 🚨 Safety Features

### Confirmation Prompts
Destructive operations require confirmation:

```bash
uds restore --latest
# ⚠️  Confirmation Required
# This restore operation will:
#   - Restore 245 packages
#   - Restore 1,847 files
#   - Restore desktop settings
#   - Restore encrypted vault
#   - Overwrite existing files: false
#   - Create backups: true
# 
# Type 'yes' to continue or 'no' to cancel:
```

### Backup Creation
Automatic backups before overwriting:

```bash
uds restore --latest --overwrite
# ✅ Success Restore completed!
# 📁 Backups created: 12 files
```

### Rollback Capability
Restore previous state if needed:

```bash
uds restore --rollback-point-id abc123
```

## 🐛 Troubleshooting

### Common Issues

1. **Permission Denied**
   ```bash
   sudo uds init --remote <url>
   ```

2. **Git Repository Issues**
   ```bash
   cd ~/.uds/soul
   git status
   git remote -v
   ```

3. **Missing Dependencies**
   ```bash
   uds doctor --fix
   ```

### Debug Mode
Enable detailed debugging:

```bash
uds -vvv --dry-run snap --message "Debug test"
```

### Log Files
Check daemon logs:

```bash
uds daemon logs --follow --lines 100
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [Clap](https://github.com/clap-rs/clap) - Command Line Argument Parser
- [Colored](https://github.com/mackwic/colored) - Colorize terminal output
- [Indicatif](https://github.com/console-rs/indicatif) - Progress bars
- [Dialoguer](https://github.com/console-rs/dialoguer) - Interactive prompts
- [Comfy-table](https://github.com/Nukesor/comfy-table) - Beautiful tables

---

**UDS CLI** - Your Ubuntu environment, perfectly synchronized. 🚀
