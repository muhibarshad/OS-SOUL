/**
 * @jest-environment node
 *
 * Contract test: the dashboard's real API client and WebSocket handling
 * against a running `uds daemon`. Skipped unless UDS_E2E_URL and
 * UDS_E2E_TOKEN are set (scripts/e2e-dashboard.sh sets them up).
 */
import { UdsClient } from '@/lib/api'
import { handleWsMessage, parseWsMessage } from '@/lib/websocket'
import { wsUrlFor } from '@/lib/connection'

const url = process.env.UDS_E2E_URL
const token = process.env.UDS_E2E_TOKEN
const home = process.env.UDS_E2E_HOME
const run = url && token && home ? describe : describe.skip

run('dashboard client against a real daemon', () => {
  const conn = { url: url!, token: token! }
  const client = new UdsClient({ getConnection: () => conn, isDemo: () => false, onUnauthorized: () => {} })

  it('reads health, status, metrics, charts and activity', async () => {
    const health = await client.getHealth()
    expect(health.status).toBe('ok')
    const status = await client.getStatus()
    expect(status.machine_id).toBe(health.machine_id)
    expect(typeof status.uptime).toBe('number')
    const metrics = await client.getMetrics()
    expect(metrics.total_snapshots).toBeGreaterThanOrEqual(0)
    expect(await client.getCharts('30d')).toHaveLength(30)
    expect(Array.isArray(await client.getActivity(10))).toBe(true)
  })

  it('rejects a wrong token with 401', async () => {
    const bad = new UdsClient({ getConnection: () => ({ url: url!, token: 'wrong' }), isDemo: () => false, onUnauthorized: () => {} })
    await expect(bad.getStatus()).rejects.toMatchObject({ status: 401 })
  })

  it('creates a snapshot, streams live events and restores a file', async () => {
    const fs = await import('fs/promises')
    const events: string[] = []
    const effects: string[] = []
    const ws = new WebSocket(wsUrlFor(conn))
    ws.onmessage = (e) => {
      const msg = parseWsMessage(String(e.data))
      if (!msg) return
      events.push(msg.type)
      const fx = handleWsMessage(msg)
      if (fx.toast) effects.push(fx.toast.title)
    }
    await new Promise<void>((res, rej) => {
      ws.onopen = () => res()
      ws.onerror = () => rej(new Error('websocket failed'))
    })

    const snap = await client.createSnapshot({ message: 'from the dashboard test', tags: ['e2e'] })
    expect(snap.file_count).toBeGreaterThan(0)
    const tree = await client.getSnapshotFiles(snap.id)
    expect(JSON.stringify(tree)).toContain('~/.bashrc')
    const content = await client.getSnapshotFileContent(snap.id, '~/.bashrc')
    const original = content.content

    await fs.appendFile(`${home}/.bashrc`, '\nalias dash="echo from dashboard test"\n')
    const deadline = Date.now() + 10000
    while (!events.includes('file_changed') && Date.now() < deadline) await new Promise((r) => setTimeout(r, 100))
    expect(events).toContain('connection_status')
    expect(events).toContain('snapshot_completed')
    expect(events).toContain('file_changed')
    expect(effects.length).toBeGreaterThan(0)

    const live = await client.getLiveFile('~/.bashrc')
    expect(live.content).toContain('from dashboard test')
    const result = await client.restoreFiles({ snapshot_id: snap.id, paths: ['~/.bashrc'], create_backups: true })
    expect(result.restored).toEqual(['~/.bashrc'])
    expect(result.backup_dir).toBeTruthy()
    expect(await fs.readFile(`${home}/.bashrc`, 'utf8')).toBe(original)

    const plan = await client.restore({ snapshot_id: snap.id, dry_run: true })
    expect(plan.dry_run).toBe(true)
    expect(plan.script).toContain('#!/usr/bin/env bash')
    expect((await client.getRestore(plan.id)).id).toBe(plan.id)
    expect(await client.getRestoreScript(plan.id)).toContain('UDS restore')
    ws.close()
  }, 30000)

  it('reads packages, machines, settings, sync and vault', async () => {
    const pkgs = await client.getPackages({})
    expect(Array.isArray(pkgs)).toBe(true)
    const stats = await client.getPackageStats()
    expect(stats.total_packages).toBe(pkgs.length)
    if (pkgs[0]) expect((await client.getPackageDetail(pkgs[0].manager, pkgs[0].name)).name).toBe(pkgs[0].name)
    const machines = await client.getMachines()
    expect(machines.some((m) => m.is_current)).toBe(true)
    const current = await client.getCurrentMachine()
    expect((await client.compareMachines(current.id, current.id)).only_in_a).toHaveLength(0)
    const settings = await client.getSettings()
    expect(settings.tracking.tracked_directories).toContain('~/.bashrc')
    const updated = await client.updateSettings({ general: { default_snapshot_message: 'dashboard test' } })
    expect(updated.general.default_snapshot_message).toBe('dashboard test')
    expect((await client.getSyncStatus()).state).toBeTruthy()
    expect((await client.testSync('/no/such/repo')).ok).toBe(false)
    const vault = await client.getVaultStatus()
    expect(typeof vault.is_locked).toBe('boolean')
    expect(Array.isArray(await client.getVaultSecrets())).toBe(true)
  })
})
