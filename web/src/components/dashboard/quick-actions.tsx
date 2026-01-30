"use client"
'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { useSyncStatus } from '@/hooks/use-dashboard-data'
import { apiClient } from '@/lib/api'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { 
  Monitor, 
  FileText, 
  Package, 
  Shield, 
  RefreshCw,
  Play
} from 'lucide-react'

const captureTypes = [
  {
    type: 'desktop',
    label: 'Desktop',
    icon: Monitor,
    description: 'Capture desktop state',
  },
  {
    type: 'dotfiles',
    label: 'Dotfiles',
    icon: FileText,
    description: 'Capture configuration files',
  },
  {
    type: 'packages',
    label: 'Packages',
    icon: Package,
    description: 'Capture installed packages',
  },
  {
    type: 'vault',
    label: 'Vault',
    icon: Shield,
    description: 'Capture secure data',
  },
]

export function QuickActions() {
  const { data: syncStatus } = useSyncStatus()
  const queryClient = useQueryClient()

  const startCaptureMutation = useMutation({
    mutationFn: (type: string) => apiClient.startCapture(type),
    onSuccess: (data, type) => {
      toast.success(`${type} capture started`, {
        description: `Session ID: ${data.sessionId}`,
      })
      queryClient.invalidateQueries({ queryKey: ['capture-sessions'] })
    },
    onError: (error, type) => {
      toast.error(`Failed to start ${type} capture`, {
        description: error.message,
      })
    },
  })

  const triggerSyncMutation = useMutation({
    mutationFn: () => apiClient.triggerSync(),
    onSuccess: () => {
      toast.success('Sync triggered successfully')
      queryClient.invalidateQueries({ queryKey: ['sync-status'] })
    },
    onError: (error) => {
      toast.error('Failed to trigger sync', {
        description: error.message,
      })
    },
  })

  return (
    <Card className="col-span-4 lg:col-span-2">
      <CardHeader>
        <CardTitle>Quick Actions</CardTitle>
      </CardHeader>
      <CardContent className="space-y-4">
        <div className="grid grid-cols-2 gap-2">
          {captureTypes.map((capture) => {
            const Icon = capture.icon
            return (
              <Button
                key={capture.type}
                variant="outline"
                className="h-auto p-3 flex flex-col items-center space-y-2"
                onClick={() => startCaptureMutation.mutate(capture.type)}
                disabled={startCaptureMutation.isPending}
              >
                <Icon className="h-5 w-5" />
                <div className="text-center">
                  <div className="text-xs font-medium">{capture.label}</div>
                  <div className="text-xs text-muted-foreground">
                    {capture.description}
                  </div>
                </div>
              </Button>
            )
          })}
        </div>

        <div className="border-t pt-4">
          <div className="flex items-center justify-between mb-2">
            <div className="flex items-center space-x-2">
              <RefreshCw className="h-4 w-4" />
              <span className="text-sm font-medium">Sync Status</span>
            </div>
            <Badge 
              variant={syncStatus?.status === 'synced' ? 'default' : 'secondary'}
            >
              {syncStatus?.status || 'unknown'}
            </Badge>
          </div>
          <Button
            variant="outline"
            size="sm"
            className="w-full"
            onClick={() => triggerSyncMutation.mutate()}
            disabled={triggerSyncMutation.isPending}
          >
            <Play className="h-3 w-3 mr-2" />
            Trigger Sync
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}