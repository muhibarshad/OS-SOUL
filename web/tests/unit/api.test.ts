import { ApiError, UdsClient, unwrapEnvelope } from '@/lib/api'
import { DemoBackend } from '@/lib/mock-data'
import { resetConnectionStateForTests, setConnectionMode } from '@/lib/connection'
import type { WsMessage } from '@/types'

type FakeInit = { method: string; headers: Record<string, string>; body?: string }

function fakeResponse(status: number, body: unknown, statusText = '') {
  const text = typeof body === 'string' ? body : JSON.stringify(body)
  return {
    ok: status >= 200 && status < 300,
    status,
    statusText,
    text: async () => text,
    json: async () => JSON.parse(text),
    blob: async () => new Blob([text]),
  } as unknown as Response
}

function makeClient(response: Response | Error, extra: Partial<ConstructorParameters<typeof UdsClient>[0]> = {}) {
  const fetchImpl = jest.fn(async (_url: string, _init: FakeInit) => {
    if (response instanceof Error) throw response
    return response
  })
  const onUnauthorized = jest.fn()
  const client = new UdsClient({
    getConnection: () => ({ url: 'http://127.0.0.1:8888', token: 'tok123' }),
    isDemo: () => false,
    fetchImpl: fetchImpl as unknown as typeof fetch,
    onUnauthorized,
    ...extra,
  })
  return { client, fetchImpl, onUnauthorized }
}

describe('unwrapEnvelope', () => {
  it('returns data from a successful envelope', () => {
    expect(unwrapEnvelope({ success: true, data: [1, 2], error: null }, 200)).toEqual([1, 2])
    expect(unwrapEnvelope({ success: true, data: null, error: null }, 200)).toBeNull()
  })

  it("throws the daemon's error message", () => {
    expect(() => unwrapEnvelope({ success: false, data: null, error: 'Snapshot not found' }, 404)).toThrow('Snapshot not found')
    try {
      unwrapEnvelope({ success: false, data: null, error: 'Snapshot not found' }, 404)
    } catch (e) {
      expect(e).toBeInstanceOf(ApiError)
      expect((e as ApiError).status).toBe(404)
    }
  })

  it('falls back to a generic message and tolerates unwrapped 2xx bodies', () => {
    expect(() => unwrapEnvelope({ success: false, data: null, error: null }, 500, 'Internal Server Error')).toThrow(
      'Request failed (HTTP 500 Internal Server Error)',
    )
    expect(() => unwrapEnvelope(null, 502)).toThrow('Request failed (HTTP 502)')
    expect(unwrapEnvelope({ id: 'x' }, 200)).toEqual({ id: 'x' })
  })
})

describe('UdsClient against a daemon', () => {
  it('sends the bearer token to the versioned URL and unwraps data', async () => {
    const { client, fetchImpl } = makeClient(fakeResponse(200, { success: true, data: [{ id: 's1' }], error: null }))
    await expect(client.getSnapshots({ machine: 'm 1' })).resolves.toEqual([{ id: 's1' }])
    const [url, init] = fetchImpl.mock.calls[0]
    expect(url).toBe('http://127.0.0.1:8888/api/v1/snapshots?machine=m+1')
    expect(init.method).toBe('GET')
    expect(init.headers.Authorization).toBe('Bearer tok123')
  })

  it('sends JSON bodies for writes', async () => {
    const { client, fetchImpl } = makeClient(fakeResponse(200, { success: true, data: { id: 'op' }, error: null }))
    await client.restore({ snapshot_id: 'abc', dry_run: true })
    const [url, init] = fetchImpl.mock.calls[0]
    expect(url).toBe('http://127.0.0.1:8888/api/v1/restore')
    expect(init.method).toBe('POST')
    expect(init.headers['Content-Type']).toBe('application/json')
    expect(JSON.parse(init.body!)).toEqual({ snapshot_id: 'abc', dry_run: true })
  })

  it('throws Error(error message) when the daemon reports failure', async () => {
    const { client } = makeClient(fakeResponse(400, { success: false, data: null, error: 'Vault is locked' }))
    await expect(client.addVaultSecret({ name: 'k', category: 'ssh_key', file_path: '~/.ssh/id_ed25519' })).rejects.toThrow(
      'Vault is locked',
    )
  })

  it('reports 401 so the app can ask for a token', async () => {
    const { client, onUnauthorized } = makeClient(fakeResponse(401, { success: false, data: null, error: 'Invalid token' }))
    await expect(client.getStatus()).rejects.toThrow('Invalid token')
    expect(onUnauthorized).toHaveBeenCalledTimes(1)
  })

  it('turns network failures into an ApiError with status 0', async () => {
    const { client } = makeClient(new TypeError('Failed to fetch'))
    await expect(client.getMetrics()).rejects.toMatchObject({ name: 'ApiError', status: 0 })
  })

  it('returns raw text for the install script', async () => {
    const { client, fetchImpl } = makeClient(fakeResponse(200, '#!/usr/bin/env bash\nsudo apt-get install -y ripgrep\n'))
    await expect(client.getRestoreScript('op_1')).resolves.toContain('apt-get install')
    expect(fetchImpl.mock.calls[0][0]).toBe('http://127.0.0.1:8888/api/v1/restore/op_1/script')
  })
})

describe('demo mode', () => {
  afterEach(() => resetConnectionStateForTests())

  it('answers from the demo backend without calling fetch', async () => {
    const demo = new DemoBackend()
    demo.speed = 0
    const { client, fetchImpl } = makeClient(fakeResponse(500, 'should not be called'), {
      isDemo: () => true,
      demo: () => demo,
    })
    const snapshots = await client.getSnapshots()
    expect(snapshots.length).toBeGreaterThanOrEqual(5)
    expect(new Set(snapshots.map((s) => s.machine_name)).size).toBe(2)
    const managers = new Set((await client.getPackages()).map((p) => p.manager))
    expect(['apt', 'snap', 'npm', 'pip', 'cargo'].every((m) => managers.has(m as never))).toBe(true)
    expect(fetchImpl).not.toHaveBeenCalled()
  })

  it('the default client follows the connection mode', async () => {
    const fetchSpy = jest.fn()
    const original = global.fetch
    global.fetch = fetchSpy as unknown as typeof fetch
    try {
      setConnectionMode('demo', null)
      const { udsClient } = await import('@/lib/api')
      const status = await udsClient.getStatus()
      expect(status).toBeTruthy()
      expect(fetchSpy).not.toHaveBeenCalled()
    } finally {
      global.fetch = original
    }
  })

  it('simulates writes: creating a snapshot adds it and emits WS-like events', async () => {
    const demo = new DemoBackend()
    demo.speed = 0
    const events: WsMessage['type'][] = []
    demo.subscribe((m) => events.push(m.type))
    const client = new UdsClient({ isDemo: () => true, demo: () => demo })

    const before = (await client.getSnapshots()).length
    const snap = await client.createSnapshot({ message: 'before upgrade', tags: ['demo'] })

    expect(snap.message).toBe('before upgrade')
    expect((await client.getSnapshots()).length).toBe(before + 1)
    expect(events[0]).toBe('snapshot_started')
    expect(events).toContain('snapshot_progress')
    expect(events[events.length - 1]).toBe('snapshot_completed')
  })

  it('returns a restore plan for a dry run without emitting restore events', async () => {
    const demo = new DemoBackend()
    demo.speed = 0
    const events: string[] = []
    demo.subscribe((m) => events.push(m.type))
    const client = new UdsClient({ isDemo: () => true, demo: () => demo })
    const [latest] = await client.getSnapshots()

    const plan = await client.restore({ snapshot_id: latest.id, dry_run: true })

    expect(plan.dry_run).toBe(true)
    expect(plan.files.length).toBeGreaterThan(0)
    expect(typeof plan.script).toBe('string')
    expect(events.some((e) => e.startsWith('restore_'))).toBe(false)
  })

  it('simulated file watcher edits the live file and emits file_changed', () => {
    const demo = new DemoBackend()
    const events: WsMessage[] = []
    demo.subscribe((m) => events.push(m))
    const before = demo.liveFile('~/.bashrc').content
    expect(demo.simulateEdit('~/.bashrc')).toBe('~/.bashrc')
    expect(demo.liveFile('~/.bashrc').content).not.toBe(before)
    expect(demo.liveFile('~/.bashrc').content).toContain('simulated demo change')
    expect(events).toEqual([expect.objectContaining({ type: 'file_changed', data: { path: '~/.bashrc', change_type: 'modified' } })])
  })
})
