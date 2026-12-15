'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { VaultManager } from '@/components/vault/vault-manager'

export default function VaultPage() {
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Vault</h1>
          <p className="text-muted-foreground">
            Encrypted SSH keys, GPG keys and credentials that travel with your snapshots
          </p>
        </div>

        <VaultManager />
      </div>
    </DashboardLayout>
  )
}