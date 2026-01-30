"use client"
'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Skeleton } from '@/components/ui/skeleton'
import { StatusBadge } from '@/components/shared/status-badge'
import { useStatus, useSnapshots, useDashboardMetrics } from '@/hooks/use-api'
import { useWebSocket } from '@/lib/websocket'
import { udsClient } from '@/lib/api'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { formatDistanceToNow } from 'date-fns'
import { 
  Camera, 
  RefreshCw, 
  Activity, 
  HardDrive, 
  Package, 
  FileText,
  Plus
} from 'lucide-react'
import Link from 'next/link'

export function DashboardOverview() {
  const { data: status, isLoading: statusLoading } = useStatus()
  const { data: snapshots, isLoading: snapshotsLoading } = useSnapshots()
  const { data: metrics, isLoading: metricsLoading } = useDashboardMetrics()
  const { messages, isConnected } = useWebSocket()
  const queryClient = useQueryClient()

  const triggerSyncMutation = useMutation({
    mutationFn: () => udsClient.triggerSync(),
    onSuccess: () => {
      toast.success('Sync triggered successfully')
      queryClient.invalidateQueries({ queryKey: ['status'] })
    },
    onError: (error) => {
      toast.error('Failed to trigger sync', {
        description: error.message,
      })
    },
  })

  const recentSnapshots = snapshots?.slice(0, 5) || []
  const recentEvents = messages.slice(-5).reverse()

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Dashboard</h1>
          <p className="text-muted-foreground">
            Overview of your development environment snapshots and sync status
          </p>
        </div>
        <div className="flex gap-2">
          <Button asChild>
            <Link href="/snapshots">
              <Plus className="h-4 w-4 mr-2" />
              Create Snapshot
            </Link>
          </Button>
          <Button
            variant="outline"
            onClick={() => triggerSyncMutation.mutate()}
            disabled={triggerSyncMutation.isPending}
          >
            <RefreshCw className="h-4 w-4 mr-2" />
            Sync
          </Button>
        </div>
      </div>

      {/* Status Cards */}
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Total Snapshots</CardTitle>
            <Camera className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            {statusLoading ? (
              <Skeleton className="h-8 w-16" />
            ) : (
              <div className="text-2xl font-bold">{status?.total_snapshots || 0}</div>
            )}
            <p className="text-xs text-muted-foreground">
              {metricsLoading ? (
                <Skeleton className="h-3 w-16" />
              ) : (
                `${metrics?.snapshots_today || 0} today`
              )}
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Total Files</CardTitle>
            <FileText className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            {metricsLoading ? (
              <Skeleton className="h-8 w-16" />
            ) : (
              <div className="text-2xl font-bold">{metrics?.total_files?.toLocaleString() || 0}</div>
            )}
            <p className="text-xs text-muted-foreground">
              Across all snapshots
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Total Packages</CardTitle>
            <Package className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            {metricsLoading ? (
              <Skeleton className="h-8 w-16" />
            ) : (
              <div className="text-2xl font-bold">{metrics?.total_packages?.toLocaleString() || 0}</div>
            )}
            <p className="text-xs text-muted-foreground">
              Tracked packages
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Storage Used</CardTitle>
            <HardDrive className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            {metricsLoading ? (
              <Skeleton className="h-8 w-16" />
            ) : (
              <div className="text-2xl font-bold">
                {metrics?.storage_used ? `${(metrics.storage_used / 1024 / 1024).toFixed(1)}MB` : '0MB'}
              </div>
            )}
            <p className="text-xs text-muted-foreground">
              Total storage
            </p>
          </CardContent>
        </Card>
      </div>

      <div className="grid gap-6 md:grid-cols-2">
        {/* Recent Snapshots */}
        <Card>
          <CardHeader className="flex flex-row items-center justify-between">
            <CardTitle>Recent Snapshots</CardTitle>
            <Button variant="ghost" size="sm" asChild>
              <Link href="/snapshots">View All</Link>
            </Button>
          </CardHeader>
          <CardContent>
            {snapshotsLoading ? (
              <div className="space-y-4">
                {Array.from({ length: 3 }).map((_, i) => (
                  <div key={i} className="flex items-center space-x-4">
                    <Skeleton className="h-10 w-10 rounded-full" />
                    <div className="space-y-2 flex-1">
                      <Skeleton className="h-4 w-32" />
                      <Skeleton className="h-3 w-24" />
                    </div>
                    <Skeleton className="h-6 w-16" />
                  </div>
                ))}
              </div>
            ) : recentSnapshots.length > 0 ? (
              <div className="space-y-4">
                {recentSnapshots.map((snapshot) => (
                  <div key={snapshot.id} className="flex items-center space-x-4">
                    <div className="flex items-center justify-center w-10 h-10 rounded-full bg-muted">
                      <Camera className="h-5 w-5" />
                    </div>
                    <div className="flex-1 space-y-1">
                      <p className="text-sm font-medium">
                        {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
                      </p>
                      <p className="text-xs text-muted-foreground">
                        {formatDistanceToNow(new Date(snapshot.timestamp), { addSuffix: true })}
                      </p>
                    </div>
                    <StatusBadge status={snapshot.status} />
                  </div>
                ))}
              </div>
            ) : (
              <div className="text-center py-8 text-muted-foreground">
                <Camera className="h-12 w-12 mx-auto mb-4 opacity-50" />
                <p>No snapshots yet</p>
                <p className="text-xs">Create your first snapshot to get started</p>
              </div>
            )}
          </CardContent>
        </Card>

        {/* System Status & Events */}
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Activity className="h-5 w-5" />
              System Status
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-4">
            {statusLoading ? (
              <div className="space-y-2">
                <Skeleton className="h-4 w-full" />
                <Skeleton className="h-4 w-3/4" />
                <Skeleton className="h-4 w-1/2" />
              </div>
            ) : status ? (
              <div className="space-y-3">
                <div className="flex items-center justify-between">
                  <span className="text-sm">Sync Status</span>
                  <StatusBadge status={status.sync_status} />
                </div>
                <div className="flex items-center justify-between">
                  <span className="text-sm">WebSocket</span>
                  <Badge variant={isConnected ? 'default' : 'destructive'}>
                    {isConnected ? 'Connected' : 'Disconnected'}
                  </Badge>
                </div>
                <div className="flex items-center justify-between">
                  <span className="text-sm">Version</span>
                  <Badge variant="outline">{status.version}</Badge>
                </div>
                {status.last_sync && (
                  <div className="flex items-center justify-between">
                    <span className="text-sm">Last Sync</span>
                    <span className="text-xs text-muted-foreground">
                      {formatDistanceToNow(new Date(status.last_sync), { addSuffix: true })}
                    </span>
                  </div>
                )}
              </div>
            ) : (
              <p className="text-muted-foreground text-center py-4">
                Unable to load system status
              </p>
            )}

            {recentEvents.length > 0 && (
              <div className="border-t pt-4">
                <h4 className="text-sm font-medium mb-2">Recent Events</h4>
                <div className="space-y-2">
                  {recentEvents.map((event, index) => (
                    <div key={index} className="text-xs text-muted-foreground">
                      <span className="font-medium">{event.type}</span>
                      <span className="ml-2">
                        {formatDistanceToNow(new Date(event.timestamp), { addSuffix: true })}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}