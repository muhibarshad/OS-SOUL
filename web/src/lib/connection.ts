'use client'

import { useSyncExternalStore } from 'react'
import type { HealthInfo } from '@/types'

/**
 * Daemon connection: where the local `uds daemon` lives, the token to talk to it,
 * and which mode the dashboard is in.
 *
 * - connected:    daemon reachable and the token is accepted
 * - demo:         no daemon reachable (or user disconnected) -> sample data
 * - unauthorized: daemon reachable but the token is missing or rejected
 * - checking:     still probing (also the value during SSR / prerender)
 */
export type ConnectionMode = 'connected' | 'demo' | 'unauthorized' | 'checking'

export interface DaemonConnection {
  url: string
  token: string
}

export interface ConnectionState {
  mode: ConnectionMode
  url: string
  token: string
  health: HealthInfo | null
  error: string | null
}

const URL_KEY = 'uds.daemon.url'
const TOKEN_KEY = 'uds.daemon.token'
const DISABLED_KEY = 'uds.daemon.disabled'

/** Strips trailing slashes and a trailing `/api/v1` so either form of env var works. */
export function normalizeDaemonUrl(url: string): string {
  let out = url.trim().replace(/\/+$/, '')
  out = out.replace(/\/api\/v1$/, '')
  return out
}

export const DEFAULT_DAEMON_URL = normalizeDaemonUrl(
  process.env.NEXT_PUBLIC_API_URL || 'http://127.0.0.1:8888',
)

function storage(): Storage | null {
  if (typeof window === 'undefined') return null
  try {
    return window.localStorage
  } catch {
    return null
  }
}

export function getConnection(): DaemonConnection {
  const s = storage()
  return {
    url: normalizeDaemonUrl(s?.getItem(URL_KEY) || DEFAULT_DAEMON_URL),
    token: s?.getItem(TOKEN_KEY) || '',
  }
}

export function setConnection(conn: Partial<DaemonConnection>): DaemonConnection {
  const s = storage()
  if (s) {
    if (conn.url !== undefined) s.setItem(URL_KEY, normalizeDaemonUrl(conn.url) || DEFAULT_DAEMON_URL)
    if (conn.token !== undefined) s.setItem(TOKEN_KEY, conn.token.trim())
    s.removeItem(DISABLED_KEY)
  }
  const next = getConnection()
  updateState({ url: next.url, token: next.token })
  return next
}

/** "Disconnect": forget the token and stay in demo mode until the user connects again. */
export function clearConnection(): void {
  const s = storage()
  if (s) {
    s.removeItem(TOKEN_KEY)
    s.removeItem(URL_KEY)
    s.setItem(DISABLED_KEY, '1')
  }
  updateState({ url: DEFAULT_DAEMON_URL, token: '', mode: 'demo', health: null, error: null })
}

export function isConnectionDisabled(): boolean {
  return storage()?.getItem(DISABLED_KEY) === '1'
}

// ---------------------------------------------------------------------------
// `#connect=<base64url(JSON {url, token})>` fragment printed by `uds connect`
// ---------------------------------------------------------------------------

export function decodeBase64Url(input: string): string {
  let b64 = input.replace(/-/g, '+').replace(/_/g, '/')
  const pad = b64.length % 4
  if (pad === 2) b64 += '=='
  else if (pad === 3) b64 += '='
  else if (pad === 1) throw new Error('invalid base64url')
  const binary = atob(b64)
  const bytes = Uint8Array.from(binary, (c) => c.charCodeAt(0))
  return new TextDecoder().decode(bytes)
}

/** Parses a location hash such as `#connect=eyJ1cmwiOi...`. Returns null when absent or invalid. */
export function parseConnectFragment(hash: string): DaemonConnection | null {
  if (!hash) return null
  const fragment = hash.startsWith('#') ? hash.slice(1) : hash
  const params = new URLSearchParams(fragment)
  const value = params.get('connect')
  if (!value) return null
  try {
    const parsed: unknown = JSON.parse(decodeBase64Url(value))
    if (!parsed || typeof parsed !== 'object') return null
    const { url, token } = parsed as Record<string, unknown>
    if (typeof token !== 'string' || !token) return null
    const finalUrl = typeof url === 'string' && url ? normalizeDaemonUrl(url) : DEFAULT_DAEMON_URL
    if (!/^https?:\/\//i.test(finalUrl)) return null
    return { url: finalUrl, token }
  } catch {
    return null
  }
}

/**
 * Reads `#connect=` from the current location once, stores url+token and removes
 * the fragment from the address bar. Returns the stored connection, if any.
 */
export function consumeConnectFragment(): DaemonConnection | null {
  if (typeof window === 'undefined') return null
  const conn = parseConnectFragment(window.location.hash)
  if (!window.location.hash.includes('connect=')) return null
  window.history.replaceState(null, '', window.location.pathname + window.location.search)
  if (!conn) return null
  return setConnection(conn)
}

// ---------------------------------------------------------------------------
// Probing
// ---------------------------------------------------------------------------

export interface ProbeResult {
  mode: Exclude<ConnectionMode, 'checking'>
  health: HealthInfo | null
  error: string | null
}

async function fetchWithTimeout(
  fetchImpl: typeof fetch,
  input: string,
  init: RequestInit,
  ms: number,
): Promise<Response> {
  const controller = typeof AbortController !== 'undefined' ? new AbortController() : null
  const timer = controller ? setTimeout(() => controller.abort(), ms) : null
  try {
    return await fetchImpl(input, { ...init, signal: controller?.signal })
  } finally {
    if (timer) clearTimeout(timer)
  }
}

/** GET /health (no token), then GET /api/v1/status with the token. */
export async function probeDaemon(
  conn: DaemonConnection,
  fetchImpl: typeof fetch = fetch,
  timeoutMs = 4000,
): Promise<ProbeResult> {
  const base = normalizeDaemonUrl(conn.url)
  let health: HealthInfo | null = null
  try {
    const res = await fetchWithTimeout(fetchImpl, `${base}/health`, { method: 'GET' }, timeoutMs)
    if (!res.ok) {
      return { mode: 'demo', health: null, error: `Daemon health check failed (HTTP ${res.status})` }
    }
    health = (await res.json()) as HealthInfo
  } catch {
    return { mode: 'demo', health: null, error: `No daemon reachable at ${base}` }
  }

  if (!conn.token) {
    return { mode: 'unauthorized', health, error: 'No token set' }
  }

  try {
    const res = await fetchWithTimeout(
      fetchImpl,
      `${base}/api/v1/status`,
      { method: 'GET', headers: { Authorization: `Bearer ${conn.token}` } },
      timeoutMs,
    )
    if (res.status === 401 || res.status === 403) {
      return { mode: 'unauthorized', health, error: 'The daemon rejected the token' }
    }
    if (!res.ok) {
      return { mode: 'connected', health, error: `Status returned HTTP ${res.status}` }
    }
    return { mode: 'connected', health, error: null }
  } catch {
    return { mode: 'demo', health: null, error: `Lost contact with daemon at ${base}` }
  }
}

/**
 * Whether we should probe the daemon without an explicit connection. Probing
 * 127.0.0.1 from a public site can trigger a "local network access" browser
 * prompt for every visitor, so on a deployed dashboard we only probe once the
 * user has connected (token stored) or when the dashboard itself runs locally.
 */
export function shouldAutoProbe(conn: DaemonConnection, hostname?: string): boolean {
  if (conn.token) return true
  const host = hostname ?? (typeof window !== 'undefined' ? window.location.hostname : '')
  return host === 'localhost' || host === '127.0.0.1' || host === '[::1]' || host === '::1'
}

// ---------------------------------------------------------------------------
// Tiny external store so non-React code (api client) can read the mode
// ---------------------------------------------------------------------------

const SERVER_STATE: ConnectionState = {
  mode: 'checking',
  url: DEFAULT_DAEMON_URL,
  token: '',
  health: null,
  error: null,
}

let state: ConnectionState = SERVER_STATE
const listeners = new Set<() => void>()

function updateState(patch: Partial<ConnectionState>) {
  state = { ...state, ...patch }
  listeners.forEach((l) => l())
}

export function getConnectionState(): ConnectionState {
  return state
}

export function setConnectionMode(mode: ConnectionMode, error: string | null = state.error) {
  if (state.mode === mode && state.error === error) return
  updateState({ mode, error })
}

export function subscribeConnection(listener: () => void): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

let inflight: Promise<ConnectionState> | null = null

/** Re-reads storage and decides the mode. Safe to call repeatedly. */
export function refreshConnection(fetchImpl: typeof fetch = fetch): Promise<ConnectionState> {
  if (inflight) return inflight
  const conn = getConnection()
  inflight = (async () => {
    if (isConnectionDisabled() || !shouldAutoProbe(conn)) {
      updateState({ ...conn, mode: 'demo', health: null, error: null })
      return state
    }
    updateState({ ...conn, mode: state.mode === 'checking' ? 'checking' : state.mode })
    const result = await probeDaemon(conn, fetchImpl)
    updateState({ ...conn, mode: result.mode, health: result.health, error: result.error })
    return state
  })().finally(() => {
    inflight = null
  })
  return inflight
}

/** For tests. */
export function resetConnectionStateForTests() {
  state = SERVER_STATE
  inflight = null
}

export function useConnection(): ConnectionState {
  return useSyncExternalStore(subscribeConnection, getConnectionState, () => SERVER_STATE)
}

export function useConnectionMode(): ConnectionMode {
  return useConnection().mode
}

/** True once data can be fetched (real daemon or demo backend). */
export function useApiReady(): boolean {
  const mode = useConnectionMode()
  return mode === 'connected' || mode === 'demo'
}

/** ws(s)://host:port/ws?token=... derived from the daemon URL. */
export function wsUrlFor(conn: DaemonConnection): string {
  const base = normalizeDaemonUrl(conn.url).replace(/^http(s?):\/\//i, (_m, s: string) => `ws${s}://`)
  return `${base}/ws?token=${encodeURIComponent(conn.token)}`
}
