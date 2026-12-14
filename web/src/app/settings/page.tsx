'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { SettingsForm } from '@/components/settings/settings-form'
import { DaemonConnectionCard } from '@/components/settings/daemon-connection-card'
import { useConnectionMode } from '@/lib/connection'

export default function SettingsPage() {
  const mode = useConnectionMode()
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Settings</h1>
          <p className="text-muted-foreground">Daemon connection, sync remote, tracking and vault preferences</p>
        </div>

        <DaemonConnectionCard />

        {mode === 'unauthorized' ? (
          <p className="text-sm text-muted-foreground">Connect with a valid token to edit the daemon&apos;s settings.</p>
        ) : (
          <SettingsForm />
        )}
      </div>
    </DashboardLayout>
  )
}
