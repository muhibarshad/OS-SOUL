'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { LoadingSpinner } from '@/components/shared/loading-spinner'
import { useMachines } from '@/hooks/use-api'
import { formatDistanceToNow } from 'date-fns'
import { Monitor, HardDrive } from 'lucide-react'

export function MachinesList() {
  const { data: machines, isLoading, error } = useMachines()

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
            <Monitor className="h-12 w-12 mx-auto mb-4 opacity-50" />
            <p>Failed to load machines</p>
            <p className="text-sm">{error.message}</p>
          </div>
        </CardContent>
      </Card>
    )
  }

  if (!machines || machines.length === 0) {
    return (
      <Card>
        <CardContent className="pt-6">
          <div className="text-center text-muted-foreground">
            <Monitor className="h-12 w-12 mx-auto mb-4 opacity-50" />
            <p>No machines found</p>
            <p className="text-sm">Machines will appear here after creating snapshots</p>
          </div>
        </CardContent>
      </Card>
    )
  }

  return (
    <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
      {machines.map((machine) => (
        <Card key={machine.id} className="hover:shadow-md transition-shadow">
          <CardHeader className="pb-3">
            <div className="flex items-center justify-between">
              <CardTitle className="text-lg flex items-center gap-2">
                <Monitor className="h-5 w-5" />
                {machine.hostname}
              </CardTitle>
              <Badge variant="outline">{machine.os}</Badge>
            </div>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="grid grid-cols-2 gap-4 text-sm">
              <div>
                <p className="text-muted-foreground">Architecture</p>
                <p className="font-medium">{machine.arch}</p>
              </div>
              <div>
                <p className="text-muted-foreground">Snapshots</p>
                <p className="font-medium">{machine.snapshot_count}</p>
              </div>
            </div>
            
            <div>
              <p className="text-sm text-muted-foreground">Last seen</p>
              <p className="text-sm font-medium">
                {formatDistanceToNow(new Date(machine.last_seen), { addSuffix: true })}
              </p>
            </div>
          </CardContent>
        </Card>
      ))}
    </div>
  )
}