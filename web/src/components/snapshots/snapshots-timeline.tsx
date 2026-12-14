'use client'

import { Card, CardContent } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { StatusBadge } from '@/components/shared/status-badge'
import { RestoreDialog } from '@/components/snapshots/restore-panel'
import { useDeleteSnapshot, useSnapshots, type SnapshotFilters } from '@/hooks/use-api'
import { useState } from 'react'
import { motion, AnimatePresence } from 'framer-motion'
import { formatDistanceToNow, format } from 'date-fns'
import { toast } from 'sonner'
import { 
  Eye, 
  RotateCcw, 
  GitCompare, 
  Trash2, 
  MoreHorizontal,
  Camera,
  Monitor,
  Package,
  FileText,
  GitCommit,
  Clock
} from 'lucide-react'
import { Snapshot } from '@/types'

interface SnapshotsTimelineProps {
  filters?: SnapshotFilters
  selectedSnapshot?: string
  onSelectSnapshot: (snapshot: Snapshot) => void
  compareMode: boolean
  selectedForComparison: string[]
  onToggleComparison: (snapshotId: string) => void
}

export function SnapshotsTimeline({ 
  filters, 
  selectedSnapshot, 
  onSelectSnapshot, 
  compareMode,
  selectedForComparison,
  onToggleComparison
}: SnapshotsTimelineProps) {
  const { data: snapshots, isPending, error } = useSnapshots(filters)
  const deleteSnapshotMutation = useDeleteSnapshot()
  const [restoreTarget, setRestoreTarget] = useState<Snapshot | null>(null)

  const handleDelete = (snapshot: Snapshot) => {
    if (confirm(`Delete snapshot "${snapshot.message || snapshot.id.slice(0, 8)}"? This cannot be undone.`)) {
      deleteSnapshotMutation.mutate(snapshot.id, {
        onSuccess: () => toast.success('Snapshot deleted'),
        onError: (e) => toast.error('Failed to delete snapshot', { description: e.message }),
      })
    }
  }

  const handleRestore = (snapshot: Snapshot) => setRestoreTarget(snapshot)

  if (isPending) {
    return (
      <div className="space-y-4">
        {Array.from({ length: 5 }).map((_, i) => (
          <Card key={i}>
            <CardContent className="p-6">
              <div className="flex items-start gap-4">
                <Skeleton className="h-12 w-12 rounded-full" />
                <div className="flex-1 space-y-2">
                  <Skeleton className="h-4 w-48" />
                  <Skeleton className="h-3 w-32" />
                  <div className="flex gap-2">
                    <Skeleton className="h-6 w-16" />
                    <Skeleton className="h-6 w-16" />
                  </div>
                </div>
                <Skeleton className="h-8 w-8" />
              </div>
            </CardContent>
          </Card>
        ))}
      </div>
    )
  }

  if (error) {
    return (
      <Card>
        <CardContent className="pt-6">
          <div className="text-center text-muted-foreground">
            <Camera className="h-12 w-12 mx-auto mb-4 opacity-50" />
            <p>Failed to load snapshots</p>
            <p className="text-sm">{error.message}</p>
          </div>
        </CardContent>
      </Card>
    )
  }

  if (!snapshots || snapshots.length === 0) {
    return (
      <Card>
        <CardContent className="pt-6">
          <div className="text-center text-muted-foreground">
            <Camera className="h-12 w-12 mx-auto mb-4 opacity-50" />
            <p>No snapshots found</p>
            <p className="text-sm">Create your first snapshot to get started</p>
          </div>
        </CardContent>
      </Card>
    )
  }

  return (
    <div className="space-y-4">
      {restoreTarget && (
        <RestoreDialog
          snapshotId={restoreTarget.id}
          snapshotLabel={restoreTarget.message || `snapshot ${restoreTarget.id.slice(0, 8)}`}
          open
          onOpenChange={(open) => !open && setRestoreTarget(null)}
        />
      )}
      <AnimatePresence>
        {snapshots.map((snapshot, index) => {
          const isSelected = selectedSnapshot === snapshot.id
          const isSelectedForComparison = selectedForComparison.includes(snapshot.id)
          
          return (
            <motion.div
              key={snapshot.id}
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -20 }}
              transition={{ duration: 0.3, delay: index * 0.05 }}
              className="relative"
            >
              {/* Timeline connector */}
              {index < snapshots.length - 1 && (
                <div className="absolute left-8 top-20 w-px h-8 bg-border z-0" />
              )}
              
              <Card 
                className={`cursor-pointer transition-all duration-200 hover:shadow-md ${
                  isSelected ? 'ring-2 ring-primary' : ''
                } ${isSelectedForComparison ? 'ring-2 ring-blue-500' : ''}`}
                onClick={() => !compareMode && onSelectSnapshot(snapshot)}
              >
                <CardContent className="p-6">
                  <div className="flex items-start gap-4">
                    {/* Timeline dot */}
                    <div className="relative z-10">
                      <div className={`w-12 h-12 rounded-full border-4 flex items-center justify-center ${
                        isSelected ? 'border-primary bg-primary' : 
                        isSelectedForComparison ? 'border-blue-500 bg-blue-500' :
                        'border-border bg-background'
                      }`}>
                        <Camera className={`h-5 w-5 ${
                          isSelected || isSelectedForComparison ? 'text-white' : 'text-muted-foreground'
                        }`} />
                      </div>
                    </div>

                    {/* Content */}
                    <div className="flex-1 min-w-0">
                      <div className="flex items-start justify-between mb-2">
                        <div>
                          <h3 className="font-semibold text-lg">
                            {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
                          </h3>
                          <div className="flex items-center gap-2 text-sm text-muted-foreground">
                            <Clock className="h-3 w-3" />
                            <span>{formatDistanceToNow(new Date(snapshot.timestamp), { addSuffix: true })}</span>
                            <span>•</span>
                            <span>{format(new Date(snapshot.timestamp), 'PPp')}</span>
                          </div>
                        </div>
                        <div className="flex items-center gap-2">
                          <StatusBadge status={snapshot.status} />
                          <StatusBadge status={snapshot.sync_status} />
                        </div>
                      </div>

                      {/* Metadata */}
                      <div className="grid grid-cols-2 md:grid-cols-4 gap-4 mb-4">
                        <div className="flex items-center gap-2 text-sm">
                          <Monitor className="h-4 w-4 text-muted-foreground" />
                          <span>{snapshot.machine_name}</span>
                        </div>
                        <div className="flex items-center gap-2 text-sm">
                          <Package className="h-4 w-4 text-muted-foreground" />
                          <span>{snapshot.package_count} packages</span>
                        </div>
                        <div className="flex items-center gap-2 text-sm">
                          <FileText className="h-4 w-4 text-muted-foreground" />
                          <span>{(snapshot.file_count || 0).toLocaleString()} files</span>
                        </div>
                        <div className="text-sm text-muted-foreground">
                          {((snapshot.size || 0) / 1024 / 1024).toFixed(1)} MB
                        </div>
                      </div>

                      {/* Git commit */}
                      {snapshot.git_commit && (
                        <div className="flex items-center gap-2 mb-3">
                          <GitCommit className="h-4 w-4 text-muted-foreground" />
                          <code className="text-xs bg-muted px-2 py-1 rounded">
                            {snapshot.git_commit}
                          </code>
                        </div>
                      )}

                      {/* Tags */}
                      {snapshot.tags && snapshot.tags.length > 0 && (
                        <div className="flex flex-wrap gap-1 mb-4">
                          {snapshot.tags.map((tag) => (
                            <Badge key={tag} variant="secondary" className="text-xs">
                              {tag}
                            </Badge>
                          ))}
                        </div>
                      )}

                      {/* Actions */}
                      <div className="flex items-center justify-between">
                        <div className="flex gap-2">
                          {compareMode ? (
                            <Button
                              variant={isSelectedForComparison ? "default" : "outline"}
                              size="sm"
                              onClick={(e) => {
                                e.stopPropagation()
                                onToggleComparison(snapshot.id)
                              }}
                            >
                              {isSelectedForComparison ? 'Selected' : 'Select'}
                            </Button>
                          ) : (
                            <>
                              <Button
                                variant="outline"
                                size="sm"
                                onClick={(e) => {
                                  e.stopPropagation()
                                  onSelectSnapshot(snapshot)
                                }}
                              >
                                <Eye className="h-3 w-3 mr-1" />
                                View
                              </Button>
                              <Button
                                variant="outline"
                                size="sm"
                                onClick={(e) => {
                                  e.stopPropagation()
                                  handleRestore(snapshot)
                                }}
                              >
                                <RotateCcw className="h-3 w-3 mr-1" />
                                Restore
                              </Button>
                            </>
                          )}
                        </div>

                        <DropdownMenu>
                          <DropdownMenuTrigger asChild>
                            <Button variant="ghost" size="sm" onClick={(e) => e.stopPropagation()}>
                              <MoreHorizontal className="h-4 w-4" />
                            </Button>
                          </DropdownMenuTrigger>
                          <DropdownMenuContent align="end">
                            <DropdownMenuItem
                              onClick={() => onSelectSnapshot(snapshot)}
                            >
                              <Eye className="h-4 w-4 mr-2" />
                              View Details
                            </DropdownMenuItem>
                            <DropdownMenuItem
                              onClick={() => onToggleComparison(snapshot.id)}
                            >
                              <GitCompare className="h-4 w-4 mr-2" />
                              Compare
                            </DropdownMenuItem>
                            <DropdownMenuItem
                              onClick={() => handleRestore(snapshot)}
                            >
                              <RotateCcw className="h-4 w-4 mr-2" />
                              Restore
                            </DropdownMenuItem>
                            <DropdownMenuItem
                              onClick={() => handleDelete(snapshot)}
                              disabled={deleteSnapshotMutation.isPending}
                              className="text-destructive"
                            >
                              <Trash2 className="h-4 w-4 mr-2" />
                              Delete
                            </DropdownMenuItem>
                          </DropdownMenuContent>
                        </DropdownMenu>
                      </div>
                    </div>
                  </div>
                </CardContent>
              </Card>
            </motion.div>
          )
        })}
      </AnimatePresence>
    </div>
  )
}