import { RESULT_TOAST, handleWsMessage, parseWsMessage, reconnectDelay } from '@/lib/websocket'
import type { WsMessage } from '@/types'

const ts = '2026-12-01T10:00:00.000Z'
const msg = (type: string, data: unknown): WsMessage => ({ type, data, timestamp: ts }) as WsMessage
const keys = (effects: { invalidate: ReadonlyArray<readonly unknown[]> }) => effects.invalidate.map((k) => k[0])

describe('parseWsMessage', () => {
  it('accepts known message types', () => {
    const parsed = parseWsMessage(JSON.stringify({ type: 'file_changed', data: { path: '~/.bashrc', change_type: 'modified' }, timestamp: ts }))
    expect(parsed).toEqual({ type: 'file_changed', data: { path: '~/.bashrc', change_type: 'modified' }, timestamp: ts })
  })

  it('rejects junk and unknown types', () => {
    expect(parseWsMessage('not json')).toBeNull()
    expect(parseWsMessage('null')).toBeNull()
    expect(parseWsMessage(JSON.stringify({ type: 'pwned', data: {} }))).toBeNull()
    expect(parseWsMessage(JSON.stringify({ data: {} }))).toBeNull()
  })

  it('fills in a missing timestamp and data', () => {
    const parsed = parseWsMessage(JSON.stringify({ type: 'sync_started' }))
    expect(parsed?.data).toEqual({})
    expect(typeof parsed?.timestamp).toBe('string')
  })
})

describe('handleWsMessage', () => {
  it('snapshot_completed refreshes snapshot data, clears progress and toasts', () => {
    const effects = handleWsMessage(
      msg('snapshot_completed', { snapshot: { id: 'c41d7e2a9b03', message: 'Nightly', package_count: 812, file_count: 41 } }),
    )
    expect(keys(effects)).toEqual(expect.arrayContaining(['snapshots', 'status', 'activity', 'metrics']))
    expect(effects.operation).toBeNull()
    expect(effects.toast).toMatchObject({ id: RESULT_TOAST.snapshot, kind: 'success', title: 'Snapshot completed' })
    expect(effects.feed?.level).toBe('success')
  })

  it('progress messages only update the running operation', () => {
    const effects = handleWsMessage(msg('sync_progress', { progress: 55, stage: 'Rebasing' }))
    expect(effects.invalidate).toEqual([])
    expect(effects.operation).toEqual({ kind: 'sync', progress: 55, stage: 'Rebasing' })
    expect(effects.toast).toBeUndefined()
  })

  it('failures toast an error with the daemon message', () => {
    expect(handleWsMessage(msg('sync_failed', { error: 'auth failed' })).toast).toMatchObject({
      id: RESULT_TOAST.sync,
      kind: 'error',
      description: 'auth failed',
    })
    expect(handleWsMessage(msg('restore_failed', { error: 'disk full' })).toast?.kind).toBe('error')
  })

  it('restore_completed summarises files written and packages left to install', () => {
    const effects = handleWsMessage(
      msg('restore_completed', {
        plan: {
          files: [
            { path: '~/.bashrc', action: 'update', size: 10 },
            { path: '~/.gitconfig', action: 'unchanged', size: 10 },
          ],
          packages: [{ manager: 'apt', name: 'ripgrep', version: '14.1.0' }],
          backup_dir: '~/.local/share/uds/backups/x',
        },
      }),
    )
    expect(effects.toast?.description).toContain('1 file(s) written')
    expect(effects.toast?.description).toContain('1 package(s)')
    expect(keys(effects)).toContain('live-file')
  })

  it('file_changed goes to the live feed and refreshes live file views', () => {
    const effects = handleWsMessage(msg('file_changed', { path: '~/.bashrc', change_type: 'modified' }))
    expect(effects.feed).toMatchObject({ type: 'file_changed', title: '~/.bashrc modified', level: 'info' })
    expect(keys(effects)).toEqual(['live-file'])
    expect(effects.toast).toBeUndefined()
  })

  it('packages_changed refreshes package queries; system_status carries the new status', () => {
    expect(keys(handleWsMessage(msg('packages_changed', { source: 'apt' })))).toEqual(['packages', 'package-stats'])
    const status = { daemon_running: true }
    expect(handleWsMessage(msg('system_status', { status })).status).toBe(status)
  })
})

describe('reconnectDelay', () => {
  it('backs off exponentially with a 30s cap', () => {
    const noJitter = () => 0
    expect([0, 1, 2, 3, 4, 5, 10].map((a) => reconnectDelay(a, noJitter))).toEqual([
      1000, 2000, 4000, 8000, 16000, 30000, 30000,
    ])
  })

  it('adds at most 20% jitter', () => {
    expect(reconnectDelay(0, () => 1)).toBe(1200)
    expect(reconnectDelay(10, () => 0.5)).toBe(33000)
  })
})
