import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { FileBrowser } from '@/components/files/file-browser'

export default function FilesPage() {
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Files</h1>
          <p className="text-muted-foreground">
            Browse files and directories from your snapshots
          </p>
        </div>

        <FileBrowser />
      </div>
    </DashboardLayout>
  )
}