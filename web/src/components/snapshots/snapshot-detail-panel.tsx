'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { StatusBadge } from '@/components/shared/status-badge'
import { useSnapshot, usePackages } from '@/hooks/use-api'
import { udsClient } from '@/lib/api'
import { useMutation } from '@tanstack/react-query'
import { motion } from 'framer-motion'
import { formatDistanceToNow, format } from 'date-fns'
import { toast } from 'sonner'
import { 
  RotateCcw, 
  X, 
  Monitor, 
  Package, 
  FileText, 
  GitCommit,
  Clock,
  HardDrive,
  Tag
} from 'lucide-react'
import { PieChart, Pie, Cell, ResponsiveContainer, Tooltip, Legend } from 'recharts'

interface SnapshotDetailPanelProps {
  snapshotId: string
  onClose: () => void
}

const COLORS = ['#0088FE', '#00C49F', '#FFBB28', '#FF8042', '#8884D8', '#82CA9D']

export function SnapshotDetailPanel({ snapshotId, onClose }: SnapshotDetailPanelProps) {
  const { data: snapshot, isLoading } = useSnapshot(snapshotId)
  const { data: packages } = usePackages(snapshotId)

  const restoreSnapshotMutation = useMutation({
    mutationFn: (id: string) => udsClient.restoreSnapshot(id),
    onSuccess: (operation) => {
      toast.success('Restore operation started', {
        description: `Operation ID: ${operation.id}`,
      })
    },
    onError: (error) => {
      toast.error('Failed to start restore', {
        description: error.message,
      })
    },
  })

  const handleRestore = () => {
    if (snapshot && confirm(`Are you sure you want to restore snapshot "${snapshot.message || snapshot.id.slice(0, 8)}"? This will overwrite your current environment.`)) {
      restoreSnapshotMutation.mutate(snapshot.id)
    }
  }

  if (isLoading) {
    return (
      <motion.div
        initial={{ opacity: 0, x: 20 }}
        animate={{ opacity: 1, x: 0 }}
        exit={{ opacity: 0, x: 20 }}
        className="space-y-6"
      >
        <div className="flex items-center justify-between">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-8 w-8" />
        </div>
        <Card>
          <CardHeader>
            <Skeleton className="h-6 w-32" />
          </CardHeader>
          <CardContent className="space-y-4">
            <Skeleton className="h-4 w-full" />
            <Skeleton className="h-4 w-3/4" />
            <Skeleton className="h-4 w-1/2" />
          </CardContent>
        </Card>
      </motion.div>
    )
  }

  if (!snapshot) {
    return (
      <motion.div
        initial={{ opacity: 0, x: 20 }}
        animate={{ opacity: 1, x: 0 }}
        exit={{ opacity: 0, x: 20 }}
        className="flex items-center justify-center h-64"
      >
        <p className="text-muted-foreground">Snapshot not found</p>
      </motion.div>
    )
  }

  // Prepare chart data
  const chartData = Object.entries(snapshot.packages_by_manager || {}).map(([manager, count]) => ({
    name: manager,
    value: count,
    color: COLORS[Object.keys(snapshot.packages_by_manager || {}).indexOf(manager) % COLORS.length]
  }))

  return (
    <motion.div
      initial={{ opacity: 0, x: 20 }}
      animate={{ opacity: 1, x: 0 }}
      exit={{ opacity: 0, x: 20 }}
      className="space-y-6"
    >
      {/* Header */}
      <div className="flex items-start justify-between">
        <div>
          <h2 className="text-2xl font-bold">
            {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
          </h2>
          <div className="flex items-center gap-2 text-sm text-muted-foreground mt-1">
            <Clock className="h-3 w-3" />
            <span>{formatDistanceToNow(new Date(snapshot.timestamp), { addSuffix: true })}</span>
            <span>•</span>
            <span>{format(new Date(snapshot.timestamp), 'PPp')}</span>
          </div>
        </div>
        <Button variant="ghost" size="sm" onClick={onClose}>
          <X className="h-4 w-4" />
        </Button>
      </div>

      {/* Metadata Card */}
      <Card>
        <CardHeader>
          <CardTitle>Snapshot Details</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid grid-cols-2 gap-4">
            <div className="flex items-center gap-2">
              <Monitor className="h-4 w-4 text-muted-foreground" />
              <div>
                <p className="text-sm text-muted-foreground">Machine</p>
                <p className="font-medium">{snapshot.machine_name}</p>
              </div>
            </div>
            <div className="flex items-center gap-2">
              <HardDrive className="h-4 w-4 text-muted-foreground" />
              <div>
                <p className="text-sm text-muted-foreground">Size</p>
                <p className="font-medium">{((snapshot.size || 0) / 1024 / 1024).toFixed(1)} MB</p>
              </div>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-4">
            <div className="flex items-center gap-2">
              <Package className="h-4 w-4 text-muted-foreground" />
              <div>
                <p className="text-sm text-muted-foreground">Packages</p>
                <p className="font-medium">{snapshot.package_count}</p>
              </div>
            </div>
            <div className="flex items-center gap-2">
              <FileText className="h-4 w-4 text-muted-foreground" />
              <div>
                <p className="text-sm text-muted-foreground">Files</p>
                <p className="font-medium">{(snapshot.file_count || 0).toLocaleString()}</p>
              </div>
            </div>
          </div>

          {snapshot.git_commit && (
            <div className="flex items-center gap-2">
              <GitCommit className="h-4 w-4 text-muted-foreground" />
              <div>
                <p className="text-sm text-muted-foreground">Git Commit</p>
                <code className="text-sm bg-muted px-2 py-1 rounded">
                  {snapshot.git_commit}
                </code>
              </div>
            </div>
          )}

          <div className="flex items-center justify-between">
            <div className="flex gap-2">
              <StatusBadge status={snapshot.status} />
              <StatusBadge status={snapshot.sync_status} />
            </div>
          </div>

          {snapshot.tags && snapshot.tags.length > 0 && (
            <div>
              <div className="flex items-center gap-2 mb-2">
                <Tag className="h-4 w-4 text-muted-foreground" />
                <p className="text-sm text-muted-foreground">Tags</p>
              </div>
              <div className="flex flex-wrap gap-1">
                {snapshot.tags.map((tag) => (
                  <Badge key={tag} variant="secondary" className="text-xs">
                    {tag}
                  </Badge>
                ))}
              </div>
            </div>
          )}
        </CardContent>
      </Card>

      {/* Package Breakdown Chart */}
      {chartData.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle>Package Breakdown</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="h-64">
              <ResponsiveContainer width="100%" height="100%">
                <PieChart>
                  <Pie
                    data={chartData}
                    cx="50%"
                    cy="50%"
                    labelLine={false}
                    label={({ name, value }) => `${name}: ${value}`}
                    outerRadius={80}
                    fill="#8884d8"
                    dataKey="value"
                  >
                    {chartData.map((entry, index) => (
                      <Cell key={`cell-${index}`} fill={entry.color} />
                    ))}
                  </Pie>
                  <Tooltip />
                  <Legend />
                </PieChart>
              </ResponsiveContainer>
            </div>
          </CardContent>
        </Card>
      )}

      {/* Top Changed Files */}
      {snapshot.top_changed_files && snapshot.top_changed_files.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle>Top Changed Files</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {snapshot.top_changed_files.map((file, index) => (
                <div key={index} className="flex items-center gap-2 p-2 bg-muted/50 rounded">
                  <FileText className="h-4 w-4 text-muted-foreground" />
                  <code className="text-sm">{file}</code>
                </div>
              ))}
            </div>
          </CardContent>
        </Card>
      )}

      {/* Diff Summary */}
      {snapshot.diff_summary && (
        <Card>
          <CardHeader>
            <CardTitle>Changes from Previous</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="grid grid-cols-3 gap-4 text-center">
              <div className="p-3 bg-green-50 dark:bg-green-950 rounded-lg">
                <p className="text-2xl font-bold text-green-600">
                  +{snapshot.diff_summary?.added_packages || 0}
                </p>
                <p className="text-sm text-muted-foreground">Added Packages</p>
              </div>
              <div className="p-3 bg-red-50 dark:bg-red-950 rounded-lg">
                <p className="text-2xl font-bold text-red-600">
                  -{snapshot.diff_summary?.removed_packages || 0}
                </p>
                <p className="text-sm text-muted-foreground">Removed Packages</p>
              </div>
              <div className="p-3 bg-yellow-50 dark:bg-yellow-950 rounded-lg">
                <p className="text-2xl font-bold text-yellow-600">
                  ~{snapshot.diff_summary?.modified_files || 0}
                </p>
                <p className="text-sm text-muted-foreground">Modified Files</p>
              </div>
            </div>
          </CardContent>
        </Card>
      )}

      {/* Actions */}
      <Card>
        <CardContent className="pt-6">
          <Button 
            onClick={handleRestore}
            disabled={restoreSnapshotMutation.isPending}
            className="w-full"
            size="lg"
          >
            <RotateCcw className="h-4 w-4 mr-2" />
            {restoreSnapshotMutation.isPending ? 'Starting Restore...' : 'Restore This Snapshot'}
          </Button>
        </CardContent>
      </Card>
    </motion.div>
  )
}