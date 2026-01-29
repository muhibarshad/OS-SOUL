'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { LoadingSpinner } from '@/components/shared/loading-spinner'
import { useVaultEntries } from '@/hooks/use-api'
import { formatDistanceToNow } from 'date-fns'
import { Shield, Key, FileText, Award, Plus } from 'lucide-react'

const typeIcons = {
  password: Key,
  key: Key,
  certificate: Award,
  note: FileText,
}

export function VaultManager() {
  const { data: vaultEntries, isLoading, error } = useVaultEntries()

  if (isLoading) {
    return (
      <div className="flex items-center justify-center py-12">
        <LoadingSpinner size="lg" />
      </div>
    )
  }

  if (error) {
    return (
      <Card>
        <CardContent className="pt-6">
          <div className="text-center text-muted-foreground">
            <Shield className="h-12 w-12 mx-auto mb-4 opacity-50" />
            <p>Failed to load vault entries</p>
            <p className="text-sm">{error.message}</p>
          </div>
        </CardContent>
      </Card>
    )
  }

  return (
    <div className="space-y-6">
      <div className="flex justify-between items-center">
        <div>
          <h2 className="text-2xl font-bold">Vault Entries</h2>
          <p className="text-muted-foreground">Secure storage for passwords, keys, and certificates</p>
        </div>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          Add Entry
        </Button>
      </div>

      {vaultEntries && vaultEntries.length > 0 ? (
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {vaultEntries.map((entry) => {
            const Icon = typeIcons[entry.type]
            return (
              <Card key={entry.id} className="hover:shadow-md transition-shadow">
                <CardHeader className="pb-3">
                  <div className="flex items-center justify-between">
                    <CardTitle className="text-lg flex items-center gap-2">
                      <Icon className="h-5 w-5" />
                      {entry.name}
                    </CardTitle>
                    <Badge variant="outline">{entry.type}</Badge>
                  </div>
                </CardHeader>
                <CardContent>
                  <div className="space-y-2">
                    <div>
                      <p className="text-sm text-muted-foreground">Created</p>
                      <p className="text-sm">
                        {formatDistanceToNow(new Date(entry.created_at), { addSuffix: true })}
                      </p>
                    </div>
                    <div>
                      <p className="text-sm text-muted-foreground">Last updated</p>
                      <p className="text-sm">
                        {formatDistanceToNow(new Date(entry.updated_at), { addSuffix: true })}
                      </p>
                    </div>
                  </div>
                </CardContent>
              </Card>
            )
          })}
        </div>
      ) : (
        <Card>
          <CardContent className="pt-6">
            <div className="text-center text-muted-foreground">
              <Shield className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p>No vault entries found</p>
              <p className="text-sm">Add your first secure entry to get started</p>
            </div>
          </CardContent>
        </Card>
      )}
    </div>
  )
}