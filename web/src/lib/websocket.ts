'use client'

import { useCallback, useEffect, useRef, useState } from 'react'
import { useQueryClient, type QueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { useConnection, wsUrlFor } from '@/lib/connection'
import { getDemoBackend } from '@/lib/mock-data'
import type { Status, WsMessage, WsMessageType } from '@/types'

// ---------------------------------------------------------------------------
// Pure part: parsing + deciding what each message means for the UI
// ---------------------------------------------------------------------------

export const WS_MESSAGE_TYPES: readonly WsMessageType[] = [
  'connection_status',
  'snapshot_started',
  'snapshot_progress',
  'snapshot_completed',
  'snapshot_failed',
  'sync_started',
  'sync_progress',
  'sync_completed',
  'sync_failed',
  'restore_started',
  'restore_progress',
  'restore_completed',
  'restore_failed',
  'file_changed',
  'packages_changed',
  'system_status',
] as const

export function parseWsMessage(raw: string): WsMessage | null {
  let parsed: unknown
  try {
    parsed = JSON.parse(raw)
  } catch {
    return null
  }
  if (!parsed || typeof parsed !== 'object') return null
  const { type, data, timestamp } = parsed as Record<string, unknown>
  if (typeof type !== 'string' || !(WS_MESSAGE_TYPES as readonly string[]).includes(type)) return null
  return {
    type,
    data: data && typeof data === 'object' ? data : {},
    timestamp: typeof timestamp === 'string' ? timestamp : new Date().toISOString(),
  } as WsMessage
}

export type OperationKind = 'snapshot' | 'sync' | 'restore'

export interface LiveOperation {
  kind: OperationKind
  progress: number
  stage: string
}

export interface FeedItem {
  id: string
  type: WsMessageType
  title: string
  detail?: string
  timestamp: string
  level: 'info' | 'success' | 'error'
  demo: boolean
}

export type ToastId = 'snapshot-result' | 'sync-result' | 'restore-result'

/** Toast ids used for operation results (see ToastEffect). */
export const RESULT_TOAST = {
  snapshot: 'snapshot-result',
  sync: 'sync-result',
  restore: 'restore-result',
} as const satisfies Record<string, ToastId>

export interface ToastEffect {
  /** Shared with the mutation toasts so a result is shown once, not twice. */
  id: ToastId
  kind: 'success' | 'error' | 'info'
  title: string
  description?: string
}

export interface WsEffects {
  /** react-query key prefixes to invalidate */
  invalidate: string[][]
  toast?: ToastEffect
  feed?: Omit<FeedItem, 'id' | 'demo'>
  /** new value for the running operation; null clears it; undefined leaves it */
  operation?: LiveOperation | null
  status?: Status
  machine?: { machine_id: string; hostname: string }
}

const SNAPSHOT_KEYS = [
  ['snapshots'],
  ['snapshot'],
  ['status'],
  ['metrics'],
  ['activity'],
  ['charts'],
  ['machines'],
  ['machine-snapshots'],
  ['packages'],
  ['package-stats'],
]
const SYNC_KEYS = [
  ['sync-status'],
  ['status'],
  ['snapshots'],
  ['machines'],
  ['machine-snapshots'],
  ['machine-packages'],
  ['machine-compare'],
  ['activity'],
  ['metrics'],
  ['vault-status'],
  ['vault-secrets'],
]
const RESTORE_KEYS = [['activity'], ['live-file'], ['status'], ['vault-secrets']]

function num(v: unknown, fallback = 0): number {
  return typeof v === 'number' && Number.isFinite(v) ? v : fallback
}

function str(v: unknown, fallback = ''): string {
  return typeof v === 'string' ? v : fallback
}

/** Maps one daemon message to UI effects. Pure: no React, no side effects. */
export function handleWsMessage(msg: WsMessage): WsEffects {
  const ts = msg.timestamp
  switch (msg.type) {
    case 'connection_status':
      return {
        invalidate: [['status']],
        machine: { machine_id: str(msg.data.machine_id), hostname: str(msg.data.hostname) },
        feed: { type: msg.type, title: `Live connection to ${str(msg.data.hostname, 'daemon')}`, timestamp: ts, level: 'info' },
      }
    case 'snapshot_started':
      return {
        invalidate: [['status']],
        operation: { kind: 'snapshot', progress: 0, stage: 'Starting capture' },
        feed: { type: msg.type, title: 'Snapshot capture started', timestamp: ts, level: 'info' },
      }
    case 'snapshot_progress':
      return { invalidate: [], operation: { kind: 'snapshot', progress: num(msg.data.progress), stage: str(msg.data.stage) } }
    case 'snapshot_completed': {
      const snap = msg.data.snapshot
      const name = snap?.message || (snap?.id ? `Snapshot ${snap.id.slice(0, 8)}` : 'Snapshot')
      return {
        invalidate: SNAPSHOT_KEYS,
        operation: null,
        toast: {
          id: RESULT_TOAST.snapshot,
          kind: 'success',
          title: 'Snapshot completed',
          description: snap ? `${name}: ${snap.package_count} packages, ${snap.file_count} files` : undefined,
        },
        feed: { type: msg.type, title: 'Snapshot completed', detail: name, timestamp: ts, level: 'success' },
      }
    }
    case 'snapshot_failed':
      return {
        invalidate: SNAPSHOT_KEYS,
        operation: null,
        toast: { id: RESULT_TOAST.snapshot, kind: 'error', title: 'Snapshot failed', description: str(msg.data.error) },
        feed: { type: msg.type, title: 'Snapshot failed', detail: str(msg.data.error), timestamp: ts, level: 'error' },
      }
    case 'sync_started':
      return {
        invalidate: [['sync-status'], ['status']],
        operation: { kind: 'sync', progress: 0, stage: 'Starting sync' },
        feed: { type: msg.type, title: 'Sync started', timestamp: ts, level: 'info' },
      }
    case 'sync_progress':
      return { invalidate: [], operation: { kind: 'sync', progress: num(msg.data.progress), stage: str(msg.data.stage) } }
    case 'sync_completed': {
      const r = msg.data.result
      return {
        invalidate: SYNC_KEYS,
        operation: null,
        toast: { id: RESULT_TOAST.sync, kind: 'success', title: 'Sync completed', description: r?.message },
        feed: { type: msg.type, title: 'Sync completed', detail: r?.message, timestamp: ts, level: 'success' },
      }
    }
    case 'sync_failed':
      return {
        invalidate: SYNC_KEYS,
        operation: null,
        toast: { id: RESULT_TOAST.sync, kind: 'error', title: 'Sync failed', description: str(msg.data.error) },
        feed: { type: msg.type, title: 'Sync failed', detail: str(msg.data.error), timestamp: ts, level: 'error' },
      }
    case 'restore_started':
      return {
        invalidate: [['status']],
        operation: { kind: 'restore', progress: 0, stage: 'Starting restore' },
        feed: {
          type: msg.type,
          title: 'Restore started',
          detail: msg.data.snapshot_id ? `from snapshot ${str(msg.data.snapshot_id).slice(0, 12)}` : undefined,
          timestamp: ts,
          level: 'info',
        },
      }
    case 'restore_progress':
      return { invalidate: [], operation: { kind: 'restore', progress: num(msg.data.progress), stage: str(msg.data.stage) } }
    case 'restore_completed': {
      const plan = msg.data.plan
      const written = plan?.files?.filter((f) => f.action !== 'unchanged').length ?? 0
      const missing = plan?.packages?.length ?? 0
      const description = plan
        ? `${written} file(s) written${plan.backup_dir ? `, backups in ${plan.backup_dir}` : ''}${missing ? `; ${missing} package(s) to install with the script` : ''}`
        : undefined
      return {
        invalidate: RESTORE_KEYS,
        operation: null,
        toast: { id: RESULT_TOAST.restore, kind: 'success', title: 'Restore completed', description },
        feed: { type: msg.type, title: 'Restore completed', detail: description, timestamp: ts, level: 'success' },
      }
    }
    case 'restore_failed':
      return {
        invalidate: RESTORE_KEYS,
        operation: null,
        toast: { id: RESULT_TOAST.restore, kind: 'error', title: 'Restore failed', description: str(msg.data.error) },
        feed: { type: msg.type, title: 'Restore failed', detail: str(msg.data.error), timestamp: ts, level: 'error' },
      }
    case 'file_changed':
      return {
        invalidate: [['live-file']],
        feed: {
          type: msg.type,
          title: `${str(msg.data.path)} ${str(msg.data.change_type, 'modified')}`,
          timestamp: ts,
          level: msg.data.change_type === 'deleted' ? 'error' : 'info',
        },
      }
    case 'packages_changed':
      return {
        invalidate: [['packages'], ['package-stats']],
        feed: {
          type: msg.type,
          title: 'Package database changed',
          detail: str(msg.data.source) || undefined,
          timestamp: ts,
          level: 'info',
        },
      }
    case 'system_status':
      return msg.data.status ? { invalidate: [], status: msg.data.status } : { invalidate: [['status']] }
    default:
      return { invalidate: [] }
  }
}

/** Exponential backoff with a cap (1s, 2s, 4s ... 30s) plus up to 20% jitter. */
export function reconnectDelay(attempt: number, random: () => number = Math.random): number {
  const base = Math.min(1000 * 2 ** Math.max(0, attempt), 30_000)
  return Math.round(base + base * 0.2 * random())
}

const FEED_LIMIT = 50
const MESSAGE_LIMIT = 100

// ---------------------------------------------------------------------------
// React hook
// ---------------------------------------------------------------------------

export interface WebSocketState {
  connected: boolean
  connecting: boolean
  reconnecting: boolean
  connectionCount: number
  messages: WsMessage[]
  lastMessage: WsMessage | null
  feed: FeedItem[]
  operation: LiveOperation | null
  demo: boolean
  daemonHostname: string | null
}

const INITIAL: WebSocketState = {
  connected: false,
  connecting: false,
  reconnecting: false,
  connectionCount: 0,
  messages: [],
  lastMessage: null,
  feed: [],
  operation: null,
  demo: false,
  daemonHostname: null,
}

function applyEffects(queryClient: QueryClient, effects: WsEffects) {
  if (effects.status) queryClient.setQueryData(['status'], effects.status)
  effects.invalidate.forEach((queryKey) => queryClient.invalidateQueries({ queryKey }))
  if (effects.toast) {
    const { id, kind, title, description } = effects.toast
    toast[kind](title, { id, description })
  }
}

let feedCounter = 0

export function useWebSocket() {
  const { mode, url, token } = useConnection()
  const queryClient = useQueryClient()
  const [state, setState] = useState<WebSocketState>(INITIAL)
  const wsRef = useRef<WebSocket | null>(null)
  const retryRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const attemptRef = useRef(0)
  const activeRef = useRef(false)

  const ingest = useCallback(
    (msg: WsMessage, demo: boolean) => {
      const effects = handleWsMessage(msg)
      applyEffects(queryClient, effects)
      setState((prev) => {
        const next: WebSocketState = {
          ...prev,
          messages: [...prev.messages.slice(-(MESSAGE_LIMIT - 1)), msg],
          lastMessage: msg,
        }
        if (effects.operation !== undefined) next.operation = effects.operation
        if (effects.machine) next.daemonHostname = effects.machine.hostname
        if (effects.feed) {
          feedCounter += 1
          next.feed = [{ ...effects.feed, id: `${Date.now()}-${feedCounter}`, demo }, ...prev.feed].slice(0, FEED_LIMIT)
        }
        return next
      })
    },
    [queryClient],
  )

  const clearRetry = () => {
    if (retryRef.current) {
      clearTimeout(retryRef.current)
      retryRef.current = null
    }
  }

  const open = useCallback(() => {
    if (!activeRef.current) return
    clearRetry()
    setState((prev) => ({ ...prev, connecting: true }))
    let ws: WebSocket
    try {
      ws = new WebSocket(wsUrlFor({ url, token }))
    } catch {
      setState((prev) => ({ ...prev, connecting: false }))
      return
    }
    wsRef.current = ws
    ws.onopen = () => {
      attemptRef.current = 0
      setState((prev) => ({
        ...prev,
        connected: true,
        connecting: false,
        reconnecting: false,
        connectionCount: prev.connectionCount + 1,
      }))
    }
    ws.onmessage = (event: MessageEvent) => {
      if (typeof event.data !== 'string') return
      const msg = parseWsMessage(event.data)
      if (msg) ingest(msg, false)
    }
    ws.onerror = () => {
      // onclose follows and schedules the reconnect
    }
    ws.onclose = () => {
      if (wsRef.current === ws) wsRef.current = null
      setState((prev) => ({ ...prev, connected: false, connecting: false, operation: null }))
      if (!activeRef.current) return
      const delayMs = reconnectDelay(attemptRef.current)
      attemptRef.current += 1
      setState((prev) => ({ ...prev, reconnecting: true }))
      retryRef.current = setTimeout(open, delayMs)
    }
  }, [url, token, ingest])

  const close = useCallback(() => {
    activeRef.current = false
    clearRetry()
    const ws = wsRef.current
    wsRef.current = null
    if (ws) {
      ws.onclose = null
      ws.close(1000, 'client closed')
    }
  }, [])

  // Real socket when connected to a daemon.
  useEffect(() => {
    if (mode !== 'connected' || !token) return
    activeRef.current = true
    attemptRef.current = 0
    setState((prev) => ({ ...prev, demo: false }))
    open()
    return () => {
      close()
      setState((prev) => ({ ...prev, connected: false, connecting: false, reconnecting: false }))
    }
  }, [mode, token, open, close])

  // Demo mode: no socket. Listen to the demo backend and simulate file watcher events.
  useEffect(() => {
    if (mode !== 'demo') return
    const demo = getDemoBackend()
    setState((prev) => ({ ...prev, demo: true, connected: false, connecting: false, reconnecting: false }))
    const unsubscribe = demo.subscribe((msg) => ingest(msg, true))
    // Simulated file watcher: the edit goes through the demo backend, which emits file_changed.
    let timer: ReturnType<typeof setTimeout>
    const schedule = (ms: number, path?: string) => {
      timer = setTimeout(() => {
        demo.simulateEdit(path)
        schedule(15_000 + Math.random() * 25_000)
      }, ms)
    }
    schedule(4_000, '~/.bashrc')
    return () => {
      unsubscribe()
      clearTimeout(timer)
    }
  }, [mode, ingest])

  const reconnect = useCallback(() => {
    if (mode !== 'connected') return
    close()
    activeRef.current = true
    attemptRef.current = 0
    open()
  }, [mode, open, close])

  const sendMessage = useCallback((message: unknown) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) wsRef.current.send(JSON.stringify(message))
  }, [])

  return {
    ...state,
    isConnected: state.connected,
    mode,
    reconnect,
    sendMessage,
  }
}

export type UseWebSocketResult = ReturnType<typeof useWebSocket>
