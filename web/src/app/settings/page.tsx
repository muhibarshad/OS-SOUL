import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { SettingsForm } from '@/components/settings/settings-form'

export default function SettingsPage() {
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Settings</h1>
          <p className="text-muted-foreground">
            Configure your UDS preferences and sync settings
          </p>
        </div>

        <SettingsForm />
      </div>
    </DashboardLayout>
  )
}