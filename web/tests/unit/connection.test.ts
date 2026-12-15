import {
  DEFAULT_DAEMON_URL,
  clearConnection,
  consumeConnectFragment,
  getConnection,
  getConnectionState,
  normalizeDaemonUrl,
  parseConnectFragment,
  probeDaemon,
  refreshConnection,
  resetConnectionStateForTests,
  shouldAutoProbe,
  wsUrlFor,
} from '@/lib/connection'

const encode = (value: unknown) => Buffer.from(JSON.stringify(value), 'utf8').toString('base64url')

type FakeResponse = { ok: boolean; status: number; json: () => Promise<unknown> }
const res = (status: number, body: unknown = {}): FakeResponse => ({
  ok: status >= 200 && status < 300,
  status,
  json: async () => body,
})

beforeEach(() => {
  window.localStorage.clear()
  window.history.replaceState(null, '', '/')
  resetConnectionStateForTests()
})

describe('normalizeDaemonUrl', () => {
  it('strips trailing slashes and /api/v1', () => {
    expect(normalizeDaemonUrl('http://127.0.0.1:8888/')).toBe('http://127.0.0.1:8888')
    expect(normalizeDaemonUrl(' http://box:9000/api/v1/ ')).toBe('http://box:9000')
  })

  it('defaults to the local daemon', () => {
    expect(DEFAULT_DAEMON_URL).toBe('http://127.0.0.1:8888')
  })
})

describe('parseConnectFragment', () => {
  it('decodes a base64url JSON payload', () => {
    const hash = `#connect=${encode({ url: 'http://127.0.0.1:8888/', token: 'tok_abc-_123' })}`
    expect(parseConnectFragment(hash)).toEqual({ url: 'http://127.0.0.1:8888', token: 'tok_abc-_123' })
  })

  it('handles unpadded payloads and non-ASCII', () => {
    const value = encode({ url: 'http://localhost:8888', token: 'tökén' })
    expect(value).not.toContain('=')
    expect(parseConnectFragment(`connect=${value}`)?.token).toBe('tökén')
  })

  it('falls back to the default URL when the payload has none', () => {
    expect(parseConnectFragment(`#connect=${encode({ token: 't' })}`)).toEqual({ url: DEFAULT_DAEMON_URL, token: 't' })
  })

  it('rejects missing, malformed or unsafe payloads', () => {
    expect(parseConnectFragment('')).toBeNull()
    expect(parseConnectFragment('#other=1')).toBeNull()
    expect(parseConnectFragment('#connect=%%%')).toBeNull()
    expect(parseConnectFragment(`#connect=${encode({ url: 'http://x' })}`)).toBeNull()
    expect(parseConnectFragment(`#connect=${encode({ url: 'javascript:alert(1)', token: 't' })}`)).toBeNull()
    expect(parseConnectFragment(`#connect=${encode('just a string')}`)).toBeNull()
  })
})

describe('consumeConnectFragment', () => {
  it('stores the connection and removes the fragment from the address bar', () => {
    window.history.replaceState(null, '', `/snapshots?x=1#connect=${encode({ url: 'http://127.0.0.1:9999', token: 'secret' })}`)
    const spy = jest.spyOn(window.history, 'replaceState')

    const conn = consumeConnectFragment()

    expect(conn).toEqual({ url: 'http://127.0.0.1:9999', token: 'secret' })
    expect(getConnection()).toEqual({ url: 'http://127.0.0.1:9999', token: 'secret' })
    expect(spy).toHaveBeenCalledWith(null, '', '/snapshots?x=1')
    expect(window.location.hash).toBe('')
    spy.mockRestore()
  })

  it('removes an invalid fragment without storing anything', () => {
    window.history.replaceState(null, '', '/#connect=garbage')
    expect(consumeConnectFragment()).toBeNull()
    expect(window.location.hash).toBe('')
    expect(getConnection().token).toBe('')
  })

  it('clears a previous Disconnect', async () => {
    clearConnection()
    window.history.replaceState(null, '', `/#connect=${encode({ token: 'again' })}`)
    consumeConnectFragment()
    expect(window.localStorage.getItem('uds.daemon.disabled')).toBeNull()
  })
})

describe('probeDaemon', () => {
  const conn = { url: 'http://127.0.0.1:8888', token: 'tok' }

  it('is connected when health and status succeed, sending the token only to /status', async () => {
    const fetchMock = jest.fn().mockResolvedValueOnce(res(200, { version: '2.0.0' })).mockResolvedValueOnce(res(200))
    const result = await probeDaemon(conn, fetchMock as unknown as typeof fetch)
    expect(result.mode).toBe('connected')
    expect(fetchMock.mock.calls[0][0]).toBe('http://127.0.0.1:8888/health')
    expect(fetchMock.mock.calls[0][1].headers).toBeUndefined()
    expect(fetchMock.mock.calls[1][0]).toBe('http://127.0.0.1:8888/api/v1/status')
    expect(fetchMock.mock.calls[1][1].headers).toEqual({ Authorization: 'Bearer tok' })
  })

  it('is demo when the daemon is unreachable', async () => {
    const fetchMock = jest.fn().mockRejectedValue(new TypeError('Failed to fetch'))
    expect((await probeDaemon(conn, fetchMock as unknown as typeof fetch)).mode).toBe('demo')
  })

  it('is unauthorized on 401 and when no token is set', async () => {
    const fetch401 = jest.fn().mockResolvedValueOnce(res(200)).mockResolvedValueOnce(res(401))
    expect((await probeDaemon(conn, fetch401 as unknown as typeof fetch)).mode).toBe('unauthorized')

    const fetchHealth = jest.fn().mockResolvedValue(res(200))
    expect((await probeDaemon({ ...conn, token: '' }, fetchHealth as unknown as typeof fetch)).mode).toBe('unauthorized')
    expect(fetchHealth).toHaveBeenCalledTimes(1)
  })
})

describe('refreshConnection (demo-mode fallback)', () => {
  it('only auto-probes with a token or on a local dashboard', () => {
    expect(shouldAutoProbe({ url: DEFAULT_DAEMON_URL, token: '' }, 'os-soul.vercel.app')).toBe(false)
    expect(shouldAutoProbe({ url: DEFAULT_DAEMON_URL, token: 't' }, 'os-soul.vercel.app')).toBe(true)
    expect(shouldAutoProbe({ url: DEFAULT_DAEMON_URL, token: '' }, 'localhost')).toBe(true)
  })

  it('falls back to demo when the daemon cannot be reached', async () => {
    window.localStorage.setItem('uds.daemon.token', 'tok')
    const fetchMock = jest.fn().mockRejectedValue(new TypeError('Failed to fetch'))
    const state = await refreshConnection(fetchMock as unknown as typeof fetch)
    expect(state.mode).toBe('demo')
    expect(getConnectionState().mode).toBe('demo')
  })

  it('stays in demo without probing after Disconnect', async () => {
    window.localStorage.setItem('uds.daemon.token', 'tok')
    clearConnection()
    const fetchMock = jest.fn()
    expect((await refreshConnection(fetchMock as unknown as typeof fetch)).mode).toBe('demo')
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('becomes connected when the daemon accepts the token', async () => {
    window.localStorage.setItem('uds.daemon.token', 'tok')
    const fetchMock = jest.fn().mockResolvedValue(res(200, { version: '2.0.0' }))
    expect((await refreshConnection(fetchMock as unknown as typeof fetch)).mode).toBe('connected')
  })
})

describe('wsUrlFor', () => {
  it('derives ws(s) URLs with the token as a query parameter', () => {
    expect(wsUrlFor({ url: 'http://127.0.0.1:8888', token: 'a b' })).toBe('ws://127.0.0.1:8888/ws?token=a%20b')
    expect(wsUrlFor({ url: 'https://box.example/api/v1', token: 't' })).toBe('wss://box.example/ws?token=t')
  })
})
