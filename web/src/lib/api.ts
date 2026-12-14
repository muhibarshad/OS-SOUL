/**
 * Client for the UDS daemon (contract: docs/API.md).
 *
 * - Every `/api/v1/*` call sends `Authorization: Bearer <token>` and unwraps
 *   `{ success, data, error }`, throwing `ApiError(error)` on failure.
 * - In demo mode (no daemon reachable) every method is answered by the
 *   in-memory demo backend from `mock-data.ts`.
 */
import {
  getConnection,
  getConnectionState,
  setConnectionMode,
  type DaemonConnection,
} from '@/lib/connection'
import { getDemoBackend, type DemoBackend } from '@/lib/mock-data'
import type {
  ActivityEvent,
  ChartData,
  ChartRange,
  DashboardMetrics,
  DeepPartial,
  FileContent,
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
} from '@/types'

export class ApiError extends Error {
  readonly status: number

  constructor(message: string, status: number) {
    super(message)
    this.name = 'ApiError'
    this.status = status
  }
}

type Query = Record<string, string | number | undefined | null>

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v)
}

/**
 * Unwraps the daemon envelope. Throws ApiError with the daemon's error message
 * when `success` is false or the HTTP status is not 2xx.
 */
export function unwrapEnvelope<T>(body: unknown, status: number, statusText = ''): T {
  const ok = status >= 200 && status < 300
  if (isRecord(body) && typeof body.success === 'boolean') {
    if (body.success && ok) return body.data as T
    const message =
      typeof body.error === 'string' && body.error ? body.error : `Request failed (HTTP ${status}${statusText ? ` ${statusText}` : ''})`
    throw new ApiError(message, ok ? 500 : status)
  }
  if (!ok) {
    const message =
      isRecord(body) && typeof body.error === 'string'
        ? body.error
        : isRecord(body) && typeof body.message === 'string'
          ? body.message
          : `Request failed (HTTP ${status}${statusText ? ` ${statusText}` : ''})`
    throw new ApiError(message, status)
  }
  // Tolerate an unwrapped body from a 2xx response.
  return body as T
}

function buildQuery(query?: Query): string {
  if (!query) return ''
  const params = new URLSearchParams()
  for (const [k, v] of Object.entries(query)) {
    if (v !== undefined && v !== null && v !== '') params.set(k, String(v))
  }
  const s = params.toString()
  return s ? `?${s}` : ''
}

export interface UdsClientOptions {
  getConnection?: () => DaemonConnection
  isDemo?: () => boolean
  demo?: () => DemoBackend
  fetchImpl?: typeof fetch
  onUnauthorized?: () => void
}

export class UdsClient {
  private readonly opts: Required<UdsClientOptions>

  constructor(opts: UdsClientOptions = {}) {
    this.opts = {
      getConnection: opts.getConnection ?? getConnection,
      isDemo: opts.isDemo ?? (() => getConnectionState().mode === 'demo'),
      demo: opts.demo ?? getDemoBackend,
      fetchImpl: opts.fetchImpl ?? ((input, init) => fetch(input, init)),
      onUnauthorized: opts.onUnauthorized ?? (() => setConnectionMode('unauthorized', 'The daemon rejected the token')),
    }
  }

  get isDemo(): boolean {
    return this.opts.isDemo()
  }

  /** Runs `fn` against the demo backend, with a short artificial latency. */
  private async demo<T>(fn: (d: DemoBackend) => T | Promise<T>): Promise<T> {
    await new Promise((r) => setTimeout(r, 120))
    return fn(this.opts.demo())
  }

  private async send(method: string, path: string, opts: { query?: Query; body?: unknown } = {}): Promise<Response> {
    const conn = this.opts.getConnection()
    const headers: Record<string, string> = { Accept: 'application/json' }
    if (conn.token) headers.Authorization = `Bearer ${conn.token}`
    if (opts.body !== undefined) headers['Content-Type'] = 'application/json'
    let res: Response
    try {
      res = await this.opts.fetchImpl(`${conn.url}/api/v1${path}${buildQuery(opts.query)}`, {
        method,
        headers,
        body: opts.body !== undefined ? JSON.stringify(opts.body) : undefined,
      })
    } catch (err) {
      throw new ApiError(
        `Cannot reach the uds daemon at ${conn.url} (${err instanceof Error ? err.message : 'network error'})`,
        0,
      )
    }
    if (res.status === 401) this.opts.onUnauthorized()
    return res
  }

  /** JSON request with envelope unwrapping. */
  async request<T>(method: string, path: string, opts: { query?: Query; body?: unknown } = {}): Promise<T> {
    const res = await this.send(method, path, opts)
    let body: unknown = null
    const text = await res.text()
    if (text) {
      try {
        body = JSON.parse(text)
      } catch {
        if (!res.ok) throw new ApiError(text.slice(0, 200) || `Request failed (HTTP ${res.status})`, res.status)
        throw new ApiError('The daemon returned an invalid JSON response', res.status)
      }
    }
    return unwrapEnvelope<T>(body, res.status, res.statusText)
  }

  /** Raw (not wrapped) endpoints. Errors may still come back as an envelope. */
  private async raw(path: string, query?: Query): Promise<Response> {
    const res = await this.send('GET', path, { query })
    if (!res.ok) {
      const text = await res.text()
      let body: unknown = text
      try {
        body = JSON.parse(text)
      } catch {
        /* plain text error */
      }
      if (typeof body === 'string') throw new ApiError(body.slice(0, 200) || `Request failed (HTTP ${res.status})`, res.status)
      unwrapEnvelope(body, res.status, res.statusText)
      throw new ApiError(`Request failed (HTTP ${res.status})`, res.status)
    }
    return res
  }

  // --- health / status ------------------------------------------------------

  async getHealth(): Promise<HealthInfo> {
    if (this.isDemo) return this.demo((d) => d.health())
    const conn = this.opts.getConnection()
    const res = await this.opts.fetchImpl(`${conn.url}/health`, { method: 'GET' })
    if (!res.ok) throw new ApiError(`Health check failed (HTTP ${res.status})`, res.status)
    return (await res.json()) as HealthInfo
  }

  getStatus(): Promise<Status> {
    return this.isDemo ? this.demo((d) => d.status()) : this.request('GET', '/status')
  }

  getMetrics(): Promise<DashboardMetrics> {
    return this.isDemo ? this.demo((d) => d.metrics()) : this.request('GET', '/metrics')
  }

  getActivity(limit?: number): Promise<ActivityEvent[]> {
    return this.isDemo ? this.demo((d) => d.getActivity(limit)) : this.request('GET', '/activity', { query: { limit } })
  }

  getCharts(range: ChartRange = '7d'): Promise<ChartData[]> {
    return this.isDemo ? this.demo((d) => d.charts(range)) : this.request('GET', '/charts', { query: { range } })
  }

  // --- snapshots ------------------------------------------------------------

  getSnapshots(filters: { machine?: string } = {}): Promise<Snapshot[]> {
    return this.isDemo
      ? this.demo((d) => d.snapshots(filters.machine))
      : this.request('GET', '/snapshots', { query: { machine: filters.machine } })
  }

  createSnapshot(input: { message?: string; tags?: string[] } = {}): Promise<Snapshot> {
    const body: { message?: string; tags?: string[] } = {}
    if (input.message) body.message = input.message
    if (input.tags?.length) body.tags = input.tags
    return this.isDemo ? this.demo((d) => d.createSnapshot(body)) : this.request('POST', '/snapshots', { body })
  }

  getSnapshot(id: string): Promise<Snapshot> {
    return this.isDemo ? this.demo((d) => d.snapshot(id)) : this.request('GET', `/snapshots/${encodeURIComponent(id)}`)
  }

  deleteSnapshot(id: string): Promise<null> {
    return this.isDemo
      ? this.demo((d) => d.deleteSnapshot(id))
      : this.request('DELETE', `/snapshots/${encodeURIComponent(id)}`)
  }

  /** a = older/base, b = newer */
  diffSnapshots(a: string, b: string): Promise<SnapshotComparison> {
    return this.isDemo
      ? this.demo((d) => d.diff(a, b))
      : this.request('GET', `/snapshots/${encodeURIComponent(a)}/diff/${encodeURIComponent(b)}`)
  }

  getSnapshotFiles(id: string): Promise<FileTreeNode[]> {
    return this.isDemo
      ? this.demo((d) => d.fileTree(id))
      : this.request('GET', `/snapshots/${encodeURIComponent(id)}/files`)
  }

  getSnapshotFileContent(id: string, path: string): Promise<FileContent> {
    return this.isDemo
      ? this.demo((d) => d.fileContent(id, path))
      : this.request('GET', `/snapshots/${encodeURIComponent(id)}/files/content`, { query: { path } })
  }

  getSnapshotFileHistory(id: string, path: string): Promise<GitFileHistory[]> {
    return this.isDemo
      ? this.demo((d) => d.fileHistory(id, path))
      : this.request('GET', `/snapshots/${encodeURIComponent(id)}/files/history`, { query: { path } })
  }

  async downloadSnapshotFile(id: string, path: string): Promise<Blob> {
    if (this.isDemo) {
      const text = await this.demo((d) => d.fileDownload(id, path))
      return new Blob([text], { type: 'text/plain' })
    }
    const res = await this.raw(`/snapshots/${encodeURIComponent(id)}/files/download`, { path })
    return res.blob()
  }

  // --- live files -----------------------------------------------------------

  getLiveFile(path: string): Promise<FileContent> {
    return this.isDemo ? this.demo((d) => d.liveFile(path)) : this.request('GET', '/files/live', { query: { path } })
  }

  writeLiveFile(path: string, content: string): Promise<null> {
    return this.isDemo
      ? this.demo((d) => d.writeLiveFile(path, content))
      : this.request('PUT', '/files/content', { body: { path, content } })
  }

  restoreFiles(req: FilesRestoreRequest): Promise<FilesRestoreResult> {
    return this.isDemo ? this.demo((d) => d.restoreFiles(req)) : this.request('POST', '/files/restore', { body: req })
  }

  // --- packages -------------------------------------------------------------

  getPackages(opts: { snapshot_id?: string; manager?: string; search?: string } = {}): Promise<Package[]> {
    return this.isDemo ? this.demo((d) => d.packages(opts)) : this.request('GET', '/packages', { query: opts })
  }

  getPackageStats(): Promise<PackageStats> {
    return this.isDemo ? this.demo((d) => d.packageStats()) : this.request('GET', '/packages/stats')
  }

  getPackageDetail(manager: string, name: string): Promise<PackageDetail> {
    return this.isDemo
      ? this.demo((d) => d.packageDetail(manager, name))
      : this.request('GET', `/packages/${encodeURIComponent(manager)}/${encodeURIComponent(name)}`)
  }

  // --- restore --------------------------------------------------------------

  restore(req: RestoreRequest): Promise<RestorePlan> {
    return this.isDemo ? this.demo((d) => d.restore(req)) : this.request('POST', '/restore', { body: req })
  }

  getRestore(opId: string): Promise<RestorePlan> {
    return this.isDemo ? this.demo((d) => d.getRestore(opId)) : this.request('GET', `/restore/${encodeURIComponent(opId)}`)
  }

  async getRestoreScript(opId: string): Promise<string> {
    if (this.isDemo) return this.demo((d) => d.restoreScript(opId))
    const res = await this.raw(`/restore/${encodeURIComponent(opId)}/script`)
    return res.text()
  }

  // --- machines -------------------------------------------------------------

  getMachines(): Promise<Machine[]> {
    return this.isDemo ? this.demo((d) => d.machinesList()) : this.request('GET', '/machines')
  }

  getCurrentMachine(): Promise<Machine> {
    return this.isDemo ? this.demo((d) => d.currentMachine()) : this.request('GET', '/machines/current')
  }

  getMachineSnapshots(id: string): Promise<Snapshot[]> {
    return this.isDemo
      ? this.demo((d) => d.machineSnapshots(id))
      : this.request('GET', `/machines/${encodeURIComponent(id)}/snapshots`)
  }

  getMachinePackages(id: string): Promise<Package[]> {
    return this.isDemo
      ? this.demo((d) => d.machinePackages(id))
      : this.request('GET', `/machines/${encodeURIComponent(id)}/packages`)
  }

  compareMachines(a: string, b: string): Promise<MachineComparison> {
    return this.isDemo
      ? this.demo((d) => d.compareMachines(a, b))
      : this.request('GET', '/machines/compare', { query: { a, b } })
  }

  // --- sync -----------------------------------------------------------------

  triggerSync(): Promise<SyncResult> {
    return this.isDemo ? this.demo((d) => d.triggerSync()) : this.request('POST', '/sync/trigger', { body: {} })
  }

  getSyncStatus(): Promise<SyncStatus> {
    return this.isDemo ? this.demo((d) => d.syncStatus()) : this.request('GET', '/sync/status')
  }

  testSync(remote_url: string): Promise<SyncTestResult> {
    return this.isDemo
      ? this.demo((d) => d.testSync(remote_url))
      : this.request('POST', '/sync/test', { body: { remote_url } })
  }

  // --- settings -------------------------------------------------------------

  getSettings(): Promise<UdsSettings> {
    return this.isDemo ? this.demo((d) => d.getSettings()) : this.request('GET', '/settings')
  }

  updateSettings(patch: DeepPartial<UdsSettings>): Promise<UdsSettings> {
    return this.isDemo ? this.demo((d) => d.updateSettings(patch)) : this.request('PUT', '/settings', { body: patch })
  }

  resetSettings(): Promise<UdsSettings> {
    return this.isDemo ? this.demo((d) => d.resetSettings()) : this.request('POST', '/settings/reset')
  }

  // --- vault ----------------------------------------------------------------

  getVaultStatus(): Promise<VaultStatusResponse> {
    return this.isDemo ? this.demo((d) => d.vaultStatus()) : this.request('GET', '/vault/status')
  }

  unlockVault(passphrase: string): Promise<VaultStatusResponse> {
    return this.isDemo
      ? this.demo((d) => d.unlockVault(passphrase))
      : this.request('POST', '/vault/unlock', { body: { passphrase } })
  }

  lockVault(): Promise<VaultStatusResponse> {
    return this.isDemo ? this.demo((d) => d.lockVault()) : this.request('POST', '/vault/lock')
  }

  getVaultSecrets(): Promise<VaultSecret[]> {
    return this.isDemo ? this.demo((d) => d.secrets()) : this.request('GET', '/vault/secrets')
  }

  addVaultSecret(input: { name: string; category: VaultSecret['category']; file_path: string }): Promise<VaultSecret> {
    return this.isDemo ? this.demo((d) => d.addSecret(input)) : this.request('POST', '/vault/secrets', { body: input })
  }

  deleteVaultSecret(id: string): Promise<null> {
    return this.isDemo
      ? this.demo((d) => d.deleteSecret(id))
      : this.request('DELETE', `/vault/secrets/${encodeURIComponent(id)}`)
  }

  restoreVaultSecret(id: string): Promise<{ path: string }> {
    return this.isDemo
      ? this.demo((d) => d.restoreSecret(id))
      : this.request('POST', `/vault/secrets/${encodeURIComponent(id)}/restore`)
  }

  getVaultAudit(): Promise<VaultAuditLog[]> {
    return this.isDemo ? this.demo((d) => d.audit()) : this.request('GET', '/vault/audit')
  }
}

export const udsClient = new UdsClient()
export default udsClient
