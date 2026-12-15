# UDS daemon API (v3 contract)

The daemon (`uds daemon`) listens on `http://127.0.0.1:8888` by default.
Every `/api/v1/*` response is wrapped:

```json
{ "success": true, "data": <T>, "error": null, "timestamp": "RFC3339" }
```

On failure `success` is false, `data` is null and `error` holds a message; the HTTP
status is 4xx/5xx.

## Auth

Every `/api/v1/*` route and `/ws` need the daemon token, which the daemon writes to
`$UDS_HOME/token` on first start and prints with `uds token`.

- HTTP: header `Authorization: Bearer <token>`
- WebSocket: `ws://127.0.0.1:8888/ws?token=<token>`
- `GET /health` needs no token and returns `{ "status": "healthy", "version", "hostname", "machine_id" }` (not wrapped).

`uds connect` prints a dashboard link of the form
`<dashboard-url>/#connect=<base64url(JSON {"url":"http://127.0.0.1:8888","token":"..."})>`.
The dashboard reads that fragment once, stores url+token in localStorage and removes the
fragment.

CORS allows any origin (the token is the protection) and answers Chrome's Private
Network Access preflight with `Access-Control-Allow-Private-Network: true`.

## Types

All shapes are the TypeScript types in `web/src/types/index.ts`. Extra fields noted below.

## Endpoints (prefix `/api/v1`)

| Method | Path | Body / query | Returns |
|---|---|---|---|
| GET | `/status` | | `Status` (`uptime` in seconds) |
| GET | `/metrics` | | `DashboardMetrics` (`storage_used` bytes, `sync_health` 0-100) |
| GET | `/activity` | `?limit=N` | `ActivityEvent[]` newest first |
| GET | `/charts` | `?range=7d\|30d\|90d` | `ChartData[]` one row per day, oldest first |
| GET | `/snapshots` | `?machine=<machine_id>` | `Snapshot[]` newest first, all machines |
| POST | `/snapshots` | `{ "message"?: string, "tags"?: string[] }` | `Snapshot` (201). Runs the real capture; progress also streams over WS |
| GET | `/snapshots/:id` | | `Snapshot` |
| DELETE | `/snapshots/:id` | | `null` |
| GET | `/snapshots/:a/diff/:b` | | `SnapshotComparison` (a = older/base, b = newer) |
| GET | `/snapshots/:id/files` | | `FileTreeNode[]` (tree rooted at `~`) |
| GET | `/snapshots/:id/files/content` | `?path=~/.bashrc` | `FileContent` (`content` is text; binary files have `is_binary: true` and `content: ""`) |
| GET | `/snapshots/:id/files/history` | `?path=` | `GitFileHistory[]` one entry per snapshot where the file changed (`commit` = snapshot id) |
| GET | `/snapshots/:id/files/download` | `?path=` | raw bytes, not wrapped |
| GET | `/files/live` | `?path=` | `FileContent` of the file on disk now |
| PUT | `/files/content` | `{ "path", "content" }` | `null`; only tracked paths may be written |
| POST | `/files/restore` | `{ "snapshot_id", "paths": string[], "create_backups"?: bool }` | `{ "restored": string[], "backup_dir": string \| null }` |
| GET | `/packages` | `?snapshot_id=&manager=&search=` | `Package[]` (latest snapshot of this machine when no id) |
| GET | `/packages/stats` | | `PackageStats` |
| GET | `/packages/:manager/:name` | | `PackageDetail` |
| POST | `/restore` | `{ "snapshot_id", "restore_files"?: bool (true), "restore_packages"?: bool (true), "dry_run"?: bool (false), "create_backups"?: bool (true) }` | `RestorePlan` (below) |
| GET | `/restore/:op_id` | | `RestorePlan` |
| GET | `/restore/:op_id/script` | | bash script text, not wrapped |
| GET | `/machines` | | `Machine[]` (this one first; others come from sync) |
| GET | `/machines/current` | | `Machine` |
| GET | `/machines/:id/snapshots` | | `Snapshot[]` |
| GET | `/machines/:id/packages` | | `Package[]` (that machine's latest snapshot) |
| GET | `/machines/compare` | `?a=<machine_id>&b=<machine_id>` | `MachineComparison` (below) |
| POST | `/sync/trigger` | `{}` | `SyncResult` (below) |
| GET | `/sync/status` | | `SyncStatus` (below) |
| POST | `/sync/test` | `{ "remote_url" }` | `{ "ok": bool, "message": string }` |
| GET | `/settings` | | `UdsSettings` (`git_credentials.https_token` is never returned) |
| PUT | `/settings` | `UdsSettings` (partial allowed) | `UdsSettings` |
| POST | `/settings/reset` | | `UdsSettings` |
| GET | `/vault/status` | | `VaultStatus` + `initialized: bool` |
| POST | `/vault/unlock` | `{ "passphrase" }` | `VaultStatus` (first unlock of an empty vault sets the passphrase) |
| POST | `/vault/lock` | | `VaultStatus` |
| GET | `/vault/secrets` | | `VaultSecret[]` metadata only |
| POST | `/vault/secrets` | `{ "name", "category", "file_path" }` | `VaultSecret` (vault must be unlocked; file is encrypted into the vault) |
| DELETE | `/vault/secrets/:id` | | `null` |
| POST | `/vault/secrets/:id/restore` | | `{ "path" }` writes the decrypted file (mode 600) |
| GET | `/vault/audit` | | `VaultAuditLog[]` newest first |

### Extra shapes

```ts
interface RestorePlan extends RestoreOperation {
  dry_run: boolean
  files: Array<{ path: string; action: 'create' | 'update' | 'unchanged'; size: number }>
  packages: Array<{ manager: string; name: string; version: string }> // missing on this machine
  script: string            // bash script that installs the missing packages
  backup_dir: string | null
}
interface MachineComparison {
  machine_a: Machine; machine_b: Machine
  only_in_a: Package[]; only_in_b: Package[]
  version_differences: Array<{ name: string; manager: string; version_a: string; version_b: string }>
  common_count: number
}
interface SyncStatus {
  configured: boolean; remote_url: string; last_sync: string | null
  state: 'idle' | 'syncing' | 'error'; last_error: string | null; ahead: number; behind: number
}
interface SyncResult { pushed: boolean; pulled: boolean; commit: string | null; machines: number; message: string }
```

## WebSocket `/ws?token=`

Every message is `{ "type": string, "data": object, "timestamp": RFC3339 }`. Types:

`connection_status` `{connected:true, machine_id, hostname}` on connect,
`snapshot_started` `{}`, `snapshot_progress` `{progress:0-100, stage}`,
`snapshot_completed` `{snapshot}`, `snapshot_failed` `{error}`,
`sync_started`, `sync_progress` `{progress, stage}`, `sync_completed` `{result}`, `sync_failed` `{error}`,
`restore_started` `{operation_id, snapshot_id}`, `restore_progress` `{progress, stage}`,
`restore_completed` `{plan}`, `restore_failed` `{error}`,
`file_changed` `{path, change_type: 'created'|'modified'|'deleted'}` (live watcher on tracked files),
`packages_changed` `{source}` (package database changed on disk),
`system_status` `{status}` every 30 s.
