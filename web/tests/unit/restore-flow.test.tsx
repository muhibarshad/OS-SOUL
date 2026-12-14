/** Restore flow against the demo backend: dry run plan first, then confirm. */
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { RestorePanel } from '@/components/snapshots/restore-panel'
import { getDemoBackend, resetDemoBackend } from '@/lib/mock-data'
import { resetConnectionStateForTests, setConnectionMode } from '@/lib/connection'

beforeEach(() => {
  resetConnectionStateForTests()
  setConnectionMode('demo', null)
  resetDemoBackend().speed = 0
})

it('shows the dry-run plan with the install script, then applies it on confirm', async () => {
  const demo = getDemoBackend()
  const oldest = demo.snapshots().at(-1)!
  const restoreSpy = jest.spyOn(demo, 'restore')

  render(
    <QueryClientProvider client={new QueryClient()}>
      <RestorePanel snapshotId={oldest.id} />
    </QueryClientProvider>,
  )

  // Plan: dry run only.
  await screen.findByText('Create')
  expect(restoreSpy).toHaveBeenCalledTimes(1)
  expect(restoreSpy.mock.calls[0][0]).toMatchObject({ snapshot_id: oldest.id, dry_run: true })
  expect(screen.getByText(`uds restore ${oldest.id} --install`)).toBeInTheDocument()

  const confirm = screen.getByRole('button', { name: /Restore \d+ file\(s\)|Mark restored/ })
  fireEvent.click(confirm)

  await waitFor(() => expect(screen.getByText(/Restore completed/)).toBeInTheDocument())
  expect(restoreSpy).toHaveBeenLastCalledWith(expect.objectContaining({ snapshot_id: oldest.id, dry_run: false }))
  expect(screen.getByText(/Demo mode: nothing was written/)).toBeInTheDocument()
})
