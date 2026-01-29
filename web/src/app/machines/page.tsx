import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { MachinesList } from '@/components/machines/machines-list'

export default function MachinesPage() {
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Machines</h1>
          <p className="text-muted-foreground">
            View all machines and their snapshot history
          </p>
        </div>

        <MachinesList />
      </div>
    </DashboardLayout>
  )
}