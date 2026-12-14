/**
 * Smoke test: pages render real demo data end to end (providers, connection
 * bootstrap, react-query, demo backend) when no daemon is reachable.
 */
import { render, screen, waitFor } from '@testing-library/react'
import { Providers } from '@/lib/providers'
import { getDemoBackend } from '@/lib/mock-data'
import { resetConnectionStateForTests } from '@/lib/connection'
import SnapshotsPage from '@/app/snapshots/page'
import HomePage from '@/app/page'
import MachinesPage from '@/app/machines/page'
import VaultPage from '@/app/vault/page'
import PackagesPage from '@/app/packages/page'
import SettingsPage from '@/app/settings/page'
import FilesPage from '@/app/files/page'

jest.mock('next/navigation', () => ({
  usePathname: () => '/',
  useRouter: () => ({ push: jest.fn(), replace: jest.fn(), back: jest.fn(), prefetch: jest.fn() }),
  useSearchParams: () => new URLSearchParams(),
}))

beforeAll(() => {
  // Browser APIs jsdom lacks.
  global.ResizeObserver = class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver
  window.matchMedia = ((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia
  getDemoBackend().speed = 0
})

beforeEach(() => {
  window.localStorage.clear()
  resetConnectionStateForTests()
  // No daemon: every probe fails, so the app must fall back to demo mode.
  global.fetch = jest.fn().mockRejectedValue(new TypeError('Failed to fetch')) as unknown as typeof fetch
})

const pages: Array<[string, () => JSX.Element, RegExp]> = [
  ['dashboard', HomePage, /atlas-workstation/],
  ['snapshots', SnapshotsPage, /atlas-workstation/],
  ['machines', MachinesPage, /nomad-laptop/],
  ['vault', VaultPage, /Secrets/],
  ['packages', PackagesPage, /ripgrep/],
  ['settings', SettingsPage, /Daemon connection/],
  ['files', FilesPage, /Tracked files/],
]

describe.each(pages)('%s page in demo mode', (_name, Page, expected) => {
  it('renders demo data without a daemon', async () => {
    render(
      <Providers>
        <Page />
      </Providers>,
    )
    await waitFor(() => expect(screen.getAllByText(expected).length).toBeGreaterThan(0), { timeout: 4000 })
    const banner =
      'Demo mode: showing sample data. Run uds daemon then uds connect on your machine to manage your real environment.'
    expect(screen.getByText((_, el) => el?.tagName === 'P' && el.textContent?.replace(/\s+/g, ' ').trim() === banner)).toBeInTheDocument()
  })
})
