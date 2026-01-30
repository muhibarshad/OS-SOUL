'use client'

import { useState } from 'react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import { useQuery } from '@tanstack/react-query'
import { udsClient } from '@/lib/api'
import { motion } from 'framer-motion'
import { formatDistanceToNow, format } from 'date-fns'
import { 
  Monitor, 
  RefreshCw, 
  Trash2, 
  HardDrive,
  Package,
  Activity,
  AlertTriangle,
  CheckCircle,
  TrendingUp,
  TrendingDown,
  Wifi,
  WifiOff,
  Copy,
  ExternalLink,
  BarChart3,
  Loader2
} from 'lucide-react'
import type { Machine, Snapshot, Package as PackageType } from '@/types'

interface MachineDetailPanelProps {
  machine: Machine
  onSync: () => void
  onRemove: () => void
  isCurrentMachine: boolean
}

export function MachineDetailPanel({ machine, onSync, onRemove, isCurrentMachine }: MachineDetailPanelProps) {
  const [activeTab, setActiveTab] = useState('overview')

  const { data: machineSnapshots, isLoading: snapshotsLoading } = useQuery({
    queryKey: ['machine-snapshots', machine.id],
    queryFn: () => udsClient.getMachineSnapshots(machine.id),
  })

  const { data: machinePackages, isLoading: packagesLoading } = useQuery({
    queryKey: ['machine-packages', machine.id],
    queryFn: () => udsClient.getMachinePackages(machine.id),
  })

  const { data: syncStats, isLoading: statsLoading } = useQuery({
    queryKey: ['machine-sync-stats', machine.id],
    queryFn: () => udsClient.getMachineSyncStats(machine.id),
  })

  const stats = syncStats as {
    total_syncs: number
    failed_syncs: number
    average_duration: number
    last_duration: number
    fastest_sync: number
    slowest_sync: number
    syncs_last_24h: number
    syncs_last_7d: number
    total_data_transferred: string
    sync_trend: 'up' | 'down'
    sync_trend_percentage: number
  } | null

  const now = new Date()
  const lastSeen = new Date(machine.last_seen)
  const minutesSinceLastSeen = (now.getTime() - lastSeen.getTime()) / (1000 * 60)
  const isActive = minutesSinceLastSeen < 5

  const lastSync = machine.last_sync ? new Date(machine.last_sync) : null
  const hoursSinceLastSync = lastSync ? (now.getTime() - lastSync.getTime()) / (1000 * 60 * 60) : null
  const isOutOfSync = !lastSync || (hoursSinceLastSync && hoursSinceLastSync > 24)

  const getStatusColor = () => {
    if (machine.sync_status === 'syncing') return 'bg-blue-100 text-blue-800 dark:bg-blue-900 dark:text-blue-300'
    if (!isActive) return 'bg-gray-100 text-gray-800 dark:bg-gray-900 dark:text-gray-300'
    if (isOutOfSync) return 'bg-amber-100 text-amber-800 dark:bg-amber-900 dark:text-amber-300'
    return 'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-300'
  }

  const getStatusIcon = () => {
    if (machine.sync_status === 'syncing') return <RefreshCw className="h-4 w-4 animate-spin" />
    if (!isActive) return <WifiOff className="h-4 w-4" />
    if (isOutOfSync) return <AlertTriangle className="h-4 w-4" />
    return <CheckCircle className="h-4 w-4" />
  }

  const copyMachineId = () => {
    navigator.clipboard.writeText(machine.id)
  }

  const uniquePackages = machinePackages?.filter(pkg => 
    pkg.installation_type === 'manual' || pkg.is_unique_to_machine
  ) || []

  return (
    <motion.div
      initial={{ opacity: 0, x: 20 }}
      animate={{ opacity: 1, x: 0 }}
      transition={{ duration: 0.3 }}
      className="space-y-6 mt-6"
    >
      {/* Machine Overview */}
      <Card>
        <CardHeader>
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <Monitor className="h-6 w-6" />
              <div>
                <CardTitle className="text-xl">{machine.hostname}</CardTitle>
                <p className="text-sm text-muted-foreground">
                  {machine.os} {machine.os_version} • {machine.arch}
                </p>
              </div>
            </div>
            <Badge className={getStatusColor()}>
              {getStatusIcon()}
              <span className="ml-2">
                {machine.sync_status === 'syncing' ? 'Syncing' :
                 !isActive ? 'Offline' :
                 isOutOfSync ? 'Out of Sync' : 'Active'}
              </span>
            </Badge>
          </div>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid grid-cols-2 gap-4">
            <div>
              <p className="text-sm font-medium text-muted-foreground">Machine ID</p>
              <div className="flex items-center gap-2 mt-1">
                <code className="text-xs bg-muted px-2 py-1 rounded">{machine.id}</code>
                <Button variant="ghost" size="sm" onClick={copyMachineId}>
                  <Copy className="h-3 w-3" />
                </Button>
              </div>
            </div>
            {machine.ip_address && (
              <div>
                <p className="text-sm font-medium text-muted-foreground">IP Address</p>
                <p className="font-mono text-sm mt-1">{machine.ip_address}</p>
              </div>
            )}
            <div>
              <p className="text-sm font-medium text-muted-foreground">Last Seen</p>
              <div className="flex items-center gap-2 mt-1">
                {isActive ? <Wifi className="h-4 w-4 text-green-600" /> : <WifiOff className="h-4 w-4 text-gray-400" />}
                <span className="text-sm">{formatDistanceToNow(lastSeen, { addSuffix: true })}</span>
              </div>
            </div>
            {lastSync && (
              <div>
                <p className="text-sm font-medium text-muted-foreground">Last Sync</p>
                <div className="flex items-center gap-2 mt-1">
                  <RefreshCw className="h-4 w-4 text-muted-foreground" />
                  <span className="text-sm">{formatDistanceToNow(lastSync, { addSuffix: true })}</span>
                </div>
              </div>
            )}
          </div>

          <div className="flex gap-2 pt-4 border-t">
            <Button onClick={onSync} disabled={machine.sync_status === 'syncing'}>
              {machine.sync_status === 'syncing' ? (
                <Loader2 className="h-4 w-4 mr-2 animate-spin" />
              ) : (
                <RefreshCw className="h-4 w-4 mr-2" />
              )}
              Sync Now
            </Button>
            {!isCurrentMachine && (
              <AlertDialog>
                <AlertDialogTrigger asChild>
                  <Button variant="destructive">
                    <Trash2 className="h-4 w-4 mr-2" />
                    Remove Machine
                  </Button>
                </AlertDialogTrigger>
                <AlertDialogContent>
                  <AlertDialogHeader>
                    <AlertDialogTitle>Remove Machine</AlertDialogTitle>
                    <AlertDialogDescription>
                      Are you sure you want to remove &quot;{machine.hostname}&quot;? This will stop syncing with this machine and remove it from your network. This action cannot be undone.
                    </AlertDialogDescription>
                  </AlertDialogHeader>
                  <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction onClick={onRemove} className="bg-destructive text-destructive-foreground hover:bg-destructive/90">
                      Remove Machine
                    </AlertDialogAction>
                  </AlertDialogFooter>
                </AlertDialogContent>
              </AlertDialog>
            )}
          </div>
        </CardContent>
      </Card>

      {/* Detailed Information Tabs */}
      <Tabs value={activeTab} onValueChange={setActiveTab}>
        <TabsList className="grid w-full grid-cols-4">
          <TabsTrigger value="overview">Overview</TabsTrigger>
          <TabsTrigger value="snapshots">Snapshots</TabsTrigger>
          <TabsTrigger value="packages">Packages</TabsTrigger>
          <TabsTrigger value="sync">Sync Stats</TabsTrigger>
        </TabsList>

        <TabsContent value="overview" className="space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
            <Card>
              <CardContent className="pt-6">
                <div className="flex items-center justify-between">
                  <div>
                    <p className="text-sm font-medium text-muted-foreground">Snapshots</p>
                    <p className="text-2xl font-bold">{machine.snapshot_count}</p>
                  </div>
                  <HardDrive className="h-8 w-8 text-muted-foreground" />
                </div>
              </CardContent>
            </Card>

            <Card>
              <CardContent className="pt-6">
                <div className="flex items-center justify-between">
                  <div>
                    <p className="text-sm font-medium text-muted-foreground">Packages</p>
                    <p className="text-2xl font-bold">{machine.package_count || 0}</p>
                  </div>
                  <Package className="h-8 w-8 text-muted-foreground" />
                </div>
              </CardContent>
            </Card>

            <Card>
              <CardContent className="pt-6">
                <div className="flex items-center justify-between">
                  <div>
                    <p className="text-sm font-medium text-muted-foreground">Unique Packages</p>
                    <p className="text-2xl font-bold">{uniquePackages.length}</p>
                  </div>
                  <BarChart3 className="h-8 w-8 text-muted-foreground" />
                </div>
              </CardContent>
            </Card>
          </div>

          {stats && (
            <Card>
              <CardHeader>
                <CardTitle className="flex items-center gap-2">
                  <Activity className="h-5 w-5" />
                  Sync Statistics
                </CardTitle>
              </CardHeader>
              <CardContent>
                <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                  <div>
                    <p className="text-sm font-medium text-muted-foreground">Total Syncs</p>
                    <p className="text-xl font-bold">{stats.total_syncs}</p>
                  </div>
                  <div>
                    <p className="text-sm font-medium text-muted-foreground">Failed Syncs</p>
                    <p className="text-xl font-bold text-red-600">{stats.failed_syncs}</p>
                  </div>
                  <div>
                    <p className="text-sm font-medium text-muted-foreground">Avg Duration</p>
                    <p className="text-xl font-bold">{stats.average_duration}s</p>
                  </div>
                  <div>
                    <p className="text-sm font-medium text-muted-foreground">Last Duration</p>
                    <p className="text-xl font-bold">{stats.last_duration}s</p>
                  </div>
                </div>
              </CardContent>
            </Card>
          )}
        </TabsContent>

        <TabsContent value="snapshots" className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <HardDrive className="h-5 w-5" />
                Snapshot History
              </CardTitle>
            </CardHeader>
            <CardContent>
              {snapshotsLoading ? (
                <div className="flex items-center justify-center py-8">
                  <Loader2 className="h-6 w-6 animate-spin" />
                </div>
              ) : machineSnapshots && machineSnapshots.length > 0 ? (
                <ScrollArea className="h-64">
                  <div className="space-y-2">
                    {machineSnapshots.map((snapshot: Snapshot) => (
                      <div key={snapshot.id} className="flex items-center justify-between p-3 border rounded-lg">
                        <div>
                          <p className="font-medium">{snapshot.message || 'Unnamed snapshot'}</p>
                          <div className="flex items-center gap-4 text-sm text-muted-foreground">
                            <span>{format(new Date(snapshot.timestamp), 'MMM d, yyyy HH:mm')}</span>
                            <span>{snapshot.file_count} files</span>
                            <span>{snapshot.package_count} packages</span>
                          </div>
                        </div>
                        <div className="flex items-center gap-2">
                          <Badge variant={snapshot.status === 'completed' ? 'default' : 'destructive'}>
                            {snapshot.status}
                          </Badge>
                          <Button variant="ghost" size="sm">
                            <ExternalLink className="h-4 w-4" />
                          </Button>
                        </div>
                      </div>
                    ))}
                  </div>
                </ScrollArea>
              ) : (
                <div className="text-center py-8 text-muted-foreground">
                  <HardDrive className="h-12 w-12 mx-auto mb-4 opacity-50" />
                  <p>No snapshots found for this machine</p>
                </div>
              )}
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="packages" className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <Package className="h-5 w-5" />
                Unique Packages ({uniquePackages.length})
              </CardTitle>
            </CardHeader>
            <CardContent>
              {packagesLoading ? (
                <div className="flex items-center justify-center py-8">
                  <Loader2 className="h-6 w-6 animate-spin" />
                </div>
              ) : uniquePackages.length > 0 ? (
                <ScrollArea className="h-64">
                  <div className="space-y-2">
                    {uniquePackages.map((pkg: PackageType) => (
                      <div key={`${pkg.name}-${pkg.manager}`} className="flex items-center justify-between p-3 border rounded-lg">
                        <div>
                          <p className="font-medium">{pkg.name}</p>
                          <div className="flex items-center gap-4 text-sm text-muted-foreground">
                            <span>v{pkg.version}</span>
                            <Badge variant="outline">{pkg.manager}</Badge>
                            <span>{pkg.installation_type}</span>
                          </div>
                        </div>
                        <Button variant="ghost" size="sm">
                          <ExternalLink className="h-4 w-4" />
                        </Button>
                      </div>
                    ))}
                  </div>
                </ScrollArea>
              ) : (
                <div className="text-center py-8 text-muted-foreground">
                  <Package className="h-12 w-12 mx-auto mb-4 opacity-50" />
                  <p>No unique packages found for this machine</p>
                </div>
              )}
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="sync" className="space-y-4">
          {statsLoading ? (
            <div className="flex items-center justify-center py-8">
              <Loader2 className="h-6 w-6 animate-spin" />
            </div>
          ) : stats ? (
            <div className="space-y-4">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <Card>
                  <CardHeader>
                    <CardTitle className="text-lg">Sync Performance</CardTitle>
                  </CardHeader>
                  <CardContent className="space-y-4">
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Success Rate</span>
                      <span className="font-bold">
                        {Math.round(((stats.total_syncs - stats.failed_syncs) / stats.total_syncs) * 100)}%
                      </span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Average Duration</span>
                      <span className="font-bold">{stats.average_duration}s</span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Fastest Sync</span>
                      <span className="font-bold text-green-600">{stats.fastest_sync}s</span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Slowest Sync</span>
                      <span className="font-bold text-red-600">{stats.slowest_sync}s</span>
                    </div>
                  </CardContent>
                </Card>

                <Card>
                  <CardHeader>
                    <CardTitle className="text-lg">Recent Activity</CardTitle>
                  </CardHeader>
                  <CardContent className="space-y-4">
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Last 24h Syncs</span>
                      <span className="font-bold">{stats.syncs_last_24h}</span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Last 7d Syncs</span>
                      <span className="font-bold">{stats.syncs_last_7d}</span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Data Transferred</span>
                      <span className="font-bold">{stats.total_data_transferred}</span>
                    </div>
                    <div className="flex items-center justify-between">
                      <span className="text-muted-foreground">Trend</span>
                      <div className="flex items-center gap-1">
                        {stats.sync_trend === 'up' ? (
                          <TrendingUp className="h-4 w-4 text-green-600" />
                        ) : (
                          <TrendingDown className="h-4 w-4 text-red-600" />
                        )}
                        <span className="font-bold">{stats.sync_trend_percentage}%</span>
                      </div>
                    </div>
                  </CardContent>
                </Card>
              </div>
            </div>
          ) : (
            <div className="text-center py-8 text-muted-foreground">
              <Activity className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p>No sync statistics available</p>
            </div>
          )}
        </TabsContent>
      </Tabs>
    </motion.div>
  )
}