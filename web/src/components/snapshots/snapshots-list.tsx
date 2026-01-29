'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { StatusBadge } from '@/components/shared/status-badge'
import { useSnapshots } from '@/hooks/use-api'
import { formatDistanceToNow } from 'date-fns'
import { Eye, Trash2, Download } from 'lucide-react'
import Link from 'next/link'

export function SnapshotsList() {
  const { data: snapshots, isLoading, error } = useSnapshots()

  if (isLoading) {
    return (
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {Array.from({ length: 6 }).map((_, i) => (
          <Card key={i}>
            <CardHeader>
              <Skeleton className="h-4 w-32" />
              <Skeleton className="h-3 w-24" />
            </CardHeader>
            <CardContent>
              <div className="space-y-2">
                <Skeleton className="h-3 w-full" />
                <Skeleton className="h-3 w-3/4" />
                <Skeleton className="h-8 w-full" />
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
            <p>No snapshots found</p>
            <p className="text-sm">Create your first snapshot to get started</p>
          </div>
        </CardContent>
      </Card>
    )
  }

  return (
    <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
      {snapshots.map((snapshot) => (
        <Card key={snapshot.id} className="hover:shadow-md transition-shadow">
          <CardHeader className="pb-3">
            <div className="flex items-center justify-between">
              <CardTitle className="text-lg">
                {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
              </CardTitle>
              <StatusBadge status={snapshot.status} />
            </div>
            <p className="text-sm text-muted-foreground">
              {formatDistanceToNow(new Date(snapshot.timestamp), { addSuffix: true })}
            </p>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="grid grid-cols-2 gap-4 text-sm">
              <div>
                <p className="text-muted-foreground">Files</p>
                <p className="font-medium">{snapshot.file_count.toLocaleString()}</p>
              </div>
              <div>
                <p className="text-muted-foreground">Packages</p>
                <p className="font-medium">{snapshot.package_count.toLocaleString()}</p>
              </div>
              <div>
                <p className="text-muted-foreground">Size</p>
                <p className="font-medium">
                  {(snapshot.size / 1024 / 1024).toFixed(1)} MB
                </p>
              </div>
              <div>
                <p className="text-muted-foreground">Sync</p>
                <StatusBadge status={snapshot.sync_status} />
              </div>
            </div>
            
            <div className="flex gap-2">
              <Button asChild size="sm" className="flex-1">
                <Link href={`/snapshots/${snapshot.id}`}>
                  <Eye className="h-3 w-3 mr-1" />
                  View
                </Link>
              </Button>
              <Button variant="outline" size="sm">
                <Download className="h-3 w-3" />
              </Button>
              <Button variant="outline" size="sm">
                <Trash2 className="h-3 w-3" />
              </Button>
            </div>
          </CardContent>
        </Card>
      ))}
    </div>
  )
}