'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Skeleton } from '@/components/ui/skeleton'
import { Progress } from '@/components/ui/progress'
import { StatusBadge } from '@/components/shared/status-badge'
import { useStatus } from '@/hooks/use-api'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import { motion } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { 
  Monitor, 
  RefreshCw, 
  Camera, 
  FileText, 
  Shield,
  Wifi,
  WifiOff
} from 'lucide-react'

function formatUptime(seconds: number): string {
  const d = Math.floor(seconds / 86400)
  const h = Math.floor((seconds % 86400) / 3600)
  const m = Math.floor((seconds % 3600) / 60)
  if (d > 0) return `${d}d ${h}h`
  if (h > 0) return `${h}h ${m}m`
  return `${m}m`
}

export function SystemStatusCard() {
  const { data: status, isPending: isLoading } = useStatus()
  const { isConnected, operation, demo } = useWebSocketContext()

  const getSyncStatusColor = (syncStatus: string) => {
    switch (syncStatus) {
      case 'idle':
      case 'synced':
        return 'text-green-500'
      case 'syncing':
        return 'text-yellow-500'
      case 'error':
      case 'conflicts':
        return 'text-red-500'
      default:
        return 'text-gray-500'
    }
  }

  const getSyncStatusBg = (syncStatus: string) => {
    switch (syncStatus) {
      case 'idle':
      case 'synced':
        return 'bg-green-500'
      case 'syncing':
        return 'bg-yellow-500'
      case 'error':
      case 'conflicts':
        return 'bg-red-500'
      default:
        return 'bg-gray-500'
    }
  }

  if (isLoading) {
    return (
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Monitor className="h-5 w-5" />
            System Status
          </CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="space-y-2">
            <Skeleton className="h-4 w-32" />
            <Skeleton className="h-6 w-24" />
          </div>
          <div className="space-y-2">
            <Skeleton className="h-4 w-28" />
            <Skeleton className="h-4 w-36" />
          </div>
          <div className="grid grid-cols-2 gap-4">
            <div className="space-y-2">
              <Skeleton className="h-4 w-20" />
              <Skeleton className="h-6 w-12" />
            </div>
            <div className="space-y-2">
              <Skeleton className="h-4 w-24" />
              <Skeleton className="h-6 w-16" />
            </div>
          </div>
        </CardContent>
      </Card>
    )
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5 }}
    >
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Monitor className="h-5 w-5" />
              System Status
            </div>
            <div className="flex items-center gap-2">
              {demo ? (
                <Badge variant="outline" className="border-amber-500 text-amber-600">Demo</Badge>
              ) : isConnected ? (
                <Wifi className="h-4 w-4 text-green-500" />
              ) : (
                <WifiOff className="h-4 w-4 text-red-500" />
              )}
              <div className={`w-2 h-2 rounded-full ${getSyncStatusBg(status?.sync_status || 'idle')}`} />
            </div>
          </CardTitle>
        </CardHeader>
        <CardContent className="space-y-6">
          {/* Machine Info */}
          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-sm text-muted-foreground">Machine</span>
              <Badge variant="outline">{status?.hostname || 'Unknown'}</Badge>
            </div>
            {status && (
              <div className="flex items-center justify-between text-xs text-muted-foreground">
                <span>uds v{status.version}</span>
                <span>up {formatUptime(status.uptime)}</span>
              </div>
            )}
          </div>

          {/* Sync Status */}
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <span className="text-sm text-muted-foreground">Sync Status</span>
              <div className="flex items-center gap-2">
                <RefreshCw className={`h-4 w-4 ${getSyncStatusColor(status?.sync_status || 'idle')} ${
                  status?.sync_status === 'syncing' ? 'animate-spin' : ''
                }`} />
                <StatusBadge status={status?.sync_status || 'idle'} />
              </div>
            </div>
            
            {operation && (
              <motion.div
                initial={{ opacity: 0, scaleX: 0 }}
                animate={{ opacity: 1, scaleX: 1 }}
                transition={{ duration: 0.3 }}
              >
                <Progress value={operation.progress} className="h-2" />
                <p className="text-xs text-muted-foreground mt-1">
                  <span className="capitalize">{operation.kind}</span>: {operation.stage || 'working'} ({operation.progress}%)
                </p>
              </motion.div>
            )}

            {status?.last_sync && (
              <p className="text-xs text-muted-foreground">
                Last sync: {formatDistanceToNow(new Date(status.last_sync), { addSuffix: true })}
              </p>
            )}
          </div>

          {/* Stats Grid */}
          <div className="grid grid-cols-2 gap-4">
            <motion.div 
              className="space-y-2"
              whileHover={{ scale: 1.02 }}
              transition={{ type: "spring", stiffness: 300 }}
            >
              <div className="flex items-center gap-2 text-sm text-muted-foreground">
                <Camera className="h-4 w-4" />
                Snapshots
              </div>
              <div className="text-2xl font-bold">{status?.total_snapshots || 0}</div>
            </motion.div>

            <motion.div 
              className="space-y-2"
              whileHover={{ scale: 1.02 }}
              transition={{ type: "spring", stiffness: 300 }}
            >
              <div className="flex items-center gap-2 text-sm text-muted-foreground">
                <FileText className="h-4 w-4" />
                Files
              </div>
              <div className="text-2xl font-bold">
                {status?.total_files?.toLocaleString() || 0}
              </div>
            </motion.div>
          </div>

          {/* Vault Status */}
          <div className="flex items-center justify-between p-3 bg-muted/50 rounded-lg">
            <div className="flex items-center gap-2">
              <Shield className="h-4 w-4" />
              <span className="text-sm font-medium">Vault</span>
            </div>
            <Badge 
              variant={status?.vault_status === 'unlocked' ? 'default' : 'secondary'}
              className={status?.vault_status === 'unlocked' ? 'bg-green-500' : ''}
            >
              {status?.vault_status === 'unlocked' ? 'Unlocked' : 'Locked'}
            </Badge>
          </div>
        </CardContent>
      </Card>
    </motion.div>
  )
}