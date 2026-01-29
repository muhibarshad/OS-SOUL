import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Skeleton } from '@/components/ui/skeleton'
import { useDashboardMetrics, useSystemStats } from '@/hooks/use-dashboard-data'
import { Activity, Database, HardDrive, RefreshCw } from 'lucide-react'
import { formatDistanceToNow } from 'date-fns'

export function StatsCards() {
  const { data: metrics, isLoading: metricsLoading } = useDashboardMetrics()
  const { data: stats, isLoading: statsLoading } = useSystemStats()

  if (metricsLoading || statsLoading) {
    return (
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
        {Array.from({ length: 4 }).map((_, i) => (
          <Card key={i}>
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <Skeleton className="h-4 w-20" />
              <Skeleton className="h-4 w-4" />
            </CardHeader>
            <CardContent>
              <Skeleton className="h-8 w-16 mb-2" />
              <Skeleton className="h-3 w-24" />
            </CardContent>
          </Card>
        ))}
      </div>
    )
  }

  return (
    <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
          <CardTitle className="text-sm font-medium">Total Sessions</CardTitle>
          <Activity className="h-4 w-4 text-muted-foreground" />
        </CardHeader>
        <CardContent>
          <div className="text-2xl font-bold">{stats?.totalSessions || 0}</div>
          <p className="text-xs text-muted-foreground">
            {metrics?.sessionsToday || 0} today
          </p>
        </CardContent>
      </Card>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
          <CardTitle className="text-sm font-medium">Total Items</CardTitle>
          <Database className="h-4 w-4 text-muted-foreground" />
        </CardHeader>
        <CardContent>
          <div className="text-2xl font-bold">{stats?.totalItems || 0}</div>
          <p className="text-xs text-muted-foreground">
            Avg {Math.round(metrics?.averageSessionSize || 0)} per session
          </p>
        </CardContent>
      </Card>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
          <CardTitle className="text-sm font-medium">Storage Used</CardTitle>
          <HardDrive className="h-4 w-4 text-muted-foreground" />
        </CardHeader>
        <CardContent>
          <div className="text-2xl font-bold">
            {stats?.totalSize ? `${(stats.totalSize / 1024 / 1024).toFixed(1)}MB` : '0MB'}
          </div>
          <p className="text-xs text-muted-foreground">
            Most captured: {metrics?.mostCapturedType || 'N/A'}
          </p>
        </CardContent>
      </Card>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
          <CardTitle className="text-sm font-medium">Sync Status</CardTitle>
          <RefreshCw className="h-4 w-4 text-muted-foreground" />
        </CardHeader>
        <CardContent>
          <div className="flex items-center space-x-2">
            <Badge 
              variant={stats?.syncStatus === 'synced' ? 'default' : 
                      stats?.syncStatus === 'pending' ? 'secondary' : 'destructive'}
            >
              {stats?.syncStatus || 'unknown'}
            </Badge>
          </div>
          <p className="text-xs text-muted-foreground mt-2">
            {stats?.lastSync ? formatDistanceToNow(new Date(stats.lastSync), { addSuffix: true }) : 'Never'}
          </p>
        </CardContent>
      </Card>
    </div>
  )
}