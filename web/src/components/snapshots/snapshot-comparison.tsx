'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { useSnapshotComparison } from '@/hooks/use-api'
import { motion } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { 
  X, 
  GitCompare, 
  Plus, 
  Minus, 
  Edit,
  Package,
  FileText,
  ArrowRight
} from 'lucide-react'

interface SnapshotComparisonProps {
  snapshotA: string
  snapshotB: string
  onClose: () => void
}

export function SnapshotComparison({ snapshotA, snapshotB, onClose }: SnapshotComparisonProps) {
  const { data: comparison, isLoading, error } = useSnapshotComparison(snapshotA, snapshotB)

  if (isLoading) {
    return (
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        exit={{ opacity: 0, y: 20 }}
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

  if (error || !comparison) {
    return (
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        exit={{ opacity: 0, y: 20 }}
        className="space-y-6"
      >
        <div className="flex items-center justify-between">
          <h2 className="text-2xl font-bold">Comparison Failed</h2>
          <Button variant="ghost" size="sm" onClick={onClose}>
            <X className="h-4 w-4" />
          </Button>
        </div>
        <Card>
          <CardContent className="pt-6">
            <p className="text-muted-foreground text-center">
              Failed to load comparison data
            </p>
          </CardContent>
        </Card>
      </motion.div>
    )
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: 20 }}
      className="space-y-6"
    >
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <GitCompare className="h-6 w-6" />
          <h2 className="text-2xl font-bold">Snapshot Comparison</h2>
        </div>
        <Button variant="ghost" size="sm" onClick={onClose}>
          <X className="h-4 w-4" />
        </Button>
      </div>

      {/* Snapshot Headers */}
      <div className="grid grid-cols-2 gap-4">
        <Card>
          <CardHeader className="pb-3">
            <CardTitle className="text-lg">
              {comparison.snapshot_a.message || `Snapshot ${comparison.snapshot_a.id.slice(0, 8)}`}
            </CardTitle>
            <p className="text-sm text-muted-foreground">
              {formatDistanceToNow(new Date(comparison.snapshot_a.timestamp), { addSuffix: true })}
            </p>
          </CardHeader>
        </Card>
        <Card>
          <CardHeader className="pb-3">
            <CardTitle className="text-lg">
              {comparison.snapshot_b.message || `Snapshot ${comparison.snapshot_b.id.slice(0, 8)}`}
            </CardTitle>
            <p className="text-sm text-muted-foreground">
              {formatDistanceToNow(new Date(comparison.snapshot_b.timestamp), { addSuffix: true })}
            </p>
          </CardHeader>
        </Card>
      </div>

      {/* Summary Stats */}
      <div className="grid grid-cols-3 gap-4">
        <Card>
          <CardContent className="pt-6 text-center">
            <div className="flex items-center justify-center gap-2 mb-2">
              <Plus className="h-5 w-5 text-green-500" />
              <span className="text-2xl font-bold text-green-500">
                {comparison.added_packages.length}
              </span>
            </div>
            <p className="text-sm text-muted-foreground">Added Packages</p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6 text-center">
            <div className="flex items-center justify-center gap-2 mb-2">
              <Minus className="h-5 w-5 text-red-500" />
              <span className="text-2xl font-bold text-red-500">
                {comparison.removed_packages.length}
              </span>
            </div>
            <p className="text-sm text-muted-foreground">Removed Packages</p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6 text-center">
            <div className="flex items-center justify-center gap-2 mb-2">
              <Edit className="h-5 w-5 text-yellow-500" />
              <span className="text-2xl font-bold text-yellow-500">
                {comparison.modified_packages.length}
              </span>
            </div>
            <p className="text-sm text-muted-foreground">Modified Packages</p>
          </CardContent>
        </Card>
      </div>

      {/* Added Packages */}
      {comparison.added_packages.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2 text-green-600">
              <Plus className="h-5 w-5" />
              Added Packages ({comparison.added_packages.length})
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {comparison.added_packages.map((pkg, index) => (
                <motion.div
                  key={index}
                  initial={{ opacity: 0, x: -20 }}
                  animate={{ opacity: 1, x: 0 }}
                  transition={{ delay: index * 0.05 }}
                  className="flex items-center justify-between p-3 bg-green-50 dark:bg-green-950 rounded-lg border border-green-200 dark:border-green-800"
                >
                  <div className="flex items-center gap-2">
                    <Package className="h-4 w-4 text-green-600" />
                    <span className="font-medium">{pkg.name}</span>
                  </div>
                  <div className="flex items-center gap-2">
                    <Badge variant="outline" className="text-green-600 border-green-600">
                      {pkg.manager}
                    </Badge>
                    <code className="text-sm bg-background px-2 py-1 rounded">
                      v{pkg.version}
                    </code>
                  </div>
                </motion.div>
              ))}
            </div>
          </CardContent>
        </Card>
      )}

      {/* Removed Packages */}
      {comparison.removed_packages.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2 text-red-600">
              <Minus className="h-5 w-5" />
              Removed Packages ({comparison.removed_packages.length})
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {comparison.removed_packages.map((pkg, index) => (
                <motion.div
                  key={index}
                  initial={{ opacity: 0, x: -20 }}
                  animate={{ opacity: 1, x: 0 }}
                  transition={{ delay: index * 0.05 }}
                  className="flex items-center justify-between p-3 bg-red-50 dark:bg-red-950 rounded-lg border border-red-200 dark:border-red-800"
                >
                  <div className="flex items-center gap-2">
                    <Package className="h-4 w-4 text-red-600" />
                    <span className="font-medium">{pkg.name}</span>
                  </div>
                  <div className="flex items-center gap-2">
                    <Badge variant="outline" className="text-red-600 border-red-600">
                      {pkg.manager}
                    </Badge>
                    <code className="text-sm bg-background px-2 py-1 rounded">
                      v{pkg.version}
                    </code>
                  </div>
                </motion.div>
              ))}
            </div>
          </CardContent>
        </Card>
      )}

      {/* Modified Packages */}
      {comparison.modified_packages.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2 text-yellow-600">
              <Edit className="h-5 w-5" />
              Modified Packages ({comparison.modified_packages.length})
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {comparison.modified_packages.map((pkg, index) => (
                <motion.div
                  key={index}
                  initial={{ opacity: 0, x: -20 }}
                  animate={{ opacity: 1, x: 0 }}
                  transition={{ delay: index * 0.05 }}
                  className="flex items-center justify-between p-3 bg-yellow-50 dark:bg-yellow-950 rounded-lg border border-yellow-200 dark:border-yellow-800"
                >
                  <div className="flex items-center gap-2">
                    <Package className="h-4 w-4 text-yellow-600" />
                    <span className="font-medium">{pkg.name}</span>
                  </div>
                  <div className="flex items-center gap-2">
                    <Badge variant="outline" className="text-yellow-600 border-yellow-600">
                      {pkg.manager}
                    </Badge>
                    <div className="flex items-center gap-2 text-sm">
                      <code className="bg-background px-2 py-1 rounded">
                        v{pkg.old_version}
                      </code>
                      <ArrowRight className="h-3 w-3 text-muted-foreground" />
                      <code className="bg-background px-2 py-1 rounded">
                        v{pkg.new_version}
                      </code>
                    </div>
                  </div>
                </motion.div>
              ))}
            </div>
          </CardContent>
        </Card>
      )}

      {/* Modified Files */}
      {comparison.modified_files.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <FileText className="h-5 w-5" />
              Modified Files ({comparison.modified_files.length})
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {comparison.modified_files.map((file, index) => (
                <motion.div
                  key={index}
                  initial={{ opacity: 0, x: -20 }}
                  animate={{ opacity: 1, x: 0 }}
                  transition={{ delay: index * 0.05 }}
                  className="flex items-center justify-between p-3 bg-muted/50 rounded-lg"
                >
                  <div className="flex items-center gap-2">
                    <FileText className="h-4 w-4 text-muted-foreground" />
                    <code className="text-sm">{file.path}</code>
                  </div>
                  <div className="flex items-center gap-2 text-sm text-muted-foreground">
                    <span>{(file.old_size / 1024).toFixed(1)}KB</span>
                    <ArrowRight className="h-3 w-3" />
                    <span>{(file.new_size / 1024).toFixed(1)}KB</span>
                  </div>
                </motion.div>
              ))}
            </div>
          </CardContent>
        </Card>
      )}

      {/* No Changes */}
      {comparison.added_packages.length === 0 && 
       comparison.removed_packages.length === 0 && 
       comparison.modified_packages.length === 0 && 
       comparison.modified_files.length === 0 && (
        <Card>
          <CardContent className="pt-6 text-center">
            <GitCompare className="h-12 w-12 mx-auto mb-4 opacity-50" />
            <p className="text-muted-foreground">No differences found between these snapshots</p>
          </CardContent>
        </Card>
      )}
    </motion.div>
  )
}