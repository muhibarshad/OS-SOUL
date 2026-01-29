import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { SnapshotsList } from '@/components/snapshots/snapshots-list'
import { CreateSnapshotDialog } from '@/components/snapshots/create-snapshot-dialog'

export default function SnapshotsPage() {
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-3xl font-bold tracking-tight">Snapshots</h1>
            <p className="text-muted-foreground">
              View and manage your development environment snapshots
            </p>
          </div>
          <CreateSnapshotDialog />
        </div>

        <SnapshotsList />
      </div>
    </DashboardLayout>
  )
}