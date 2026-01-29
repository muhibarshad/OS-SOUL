import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { SnapshotDetail } from '@/components/snapshots/snapshot-detail'

interface SnapshotDetailPageProps {
  params: {
    id: string
  }
}

export default function SnapshotDetailPage({ params }: SnapshotDetailPageProps) {
  return (
    <DashboardLayout>
      <SnapshotDetail snapshotId={params.id} />
    </DashboardLayout>
  )
}