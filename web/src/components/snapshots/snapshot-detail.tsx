'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { Skeleton } from '@/components/ui/skeleton'
import { StatusBadge } from '@/components/shared/status-badge'
import { LoadingSpinner } from '@/components/shared/loading-spinner'
import { useSnapshot, useFiles, usePackages, useVaultEntries } from '@/hooks/use-api'
import { formatDistanceToNow, format } from 'date-fns'
import { ArrowLeft, Download, RefreshCw, Trash2 } from 'lucide-react'
import Link from 'next/link'

interface SnapshotDetailProps {
  snapshotId: string
}

export function SnapshotDetail({ snapshotId }: SnapshotDetailProps) {
  const { data: snapshot, isLoading, error } = useSnapshot(snapshotId)
  const { data: files, isLoading: filesLoading } = useFiles(snapshotId)
  const { data: packages, isLoading: packagesLoading } = usePackages(snapshotId)
  const { data: vaultEntries, isLoading: vaultLoading } = useVaultEntries(snapshotId)

  if (isLoading) {
    return (
      <div className="space-y-6">
        <div className="flex items-center gap-4">
          <Skeleton className="h-8 w-8" />
          <Skeleton className="h-8 w-48" />
        </div>
        <div className="grid gap-6 md:grid-cols-3">
          {Array.from({ length: 3 }).map((_, i) => (
            <Card key={i}>
              <CardHeader>
                <Skeleton className="h-4 w-24" />
              </CardHeader>
              <CardContent>
                <Skeleton className="h-8 w-16" />
              </CardContent>
            </Card>
          ))}
        </div>
      </div>
    )
  }

  if (error || !snapshot) {
    return (
      <div className="space-y-6">
        <div className="flex items-center gap-4">
          <Button variant="ghost" size="sm" asChild>
            <Link href="/snapshots">
              <ArrowLeft className="h-4 w-4 mr-2" />
              Back to Snapshots
            </Link>
          </Button>
        </div>
        <Card>
          <CardContent className="pt-6">
            <div className="text-center text-muted-foreground">
              <p>Snapshot not found</p>
              <p className="text-sm">{error?.message}</p>
            </div>
          </CardContent>
        </Card>
      </div>
    )
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-4">
          <Button variant="ghost" size="sm" asChild>
            <Link href="/snapshots">
              <ArrowLeft className="h-4 w-4 mr-2" />
              Back to Snapshots
            </Link>
          </Button>
          <div>
            <h1 className="text-3xl font-bold tracking-tight">
              {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
            </h1>
            <p className="text-muted-foreground">
              Created {formatDistanceToNow(new Date(snapshot.timestamp), { addSuffix: true })} 
              on {format(new Date(snapshot.timestamp), 'PPP')}
            </p>
          </div>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" size="sm">
            <Download className="h-4 w-4 mr-2" />
            Export
          </Button>
          <Button variant="outline" size="sm">
            <RefreshCw className="h-4 w-4 mr-2" />
            Sync
          </Button>
          <Button variant="outline" size="sm">
            <Trash2 className="h-4 w-4 mr-2" />
            Delete
          </Button>
        </div>
      </div>

      <div className="grid gap-6 md:grid-cols-4">
        <Card>
          <CardHeader className="pb-3">
            <CardTitle className="text-sm font-medium">Status</CardTitle>
          </CardHeader>
          <CardContent>
            <StatusBadge status={snapshot.status} />
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-3">
            <CardTitle className="text-sm font-medium">Files</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">{(snapshot.file_count || 0).toLocaleString()}</div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-3">
            <CardTitle className="text-sm font-medium">Packages</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">{(snapshot.package_count || 0).toLocaleString()}</div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="pb-3">
            <CardTitle className="text-sm font-medium">Size</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">
              {((snapshot.size || 0) / 1024 / 1024).toFixed(1)} MB
            </div>
          </CardContent>
        </Card>
      </div>

      <Tabs defaultValue="files" className="space-y-4">
        <TabsList>
          <TabsTrigger value="files">Files</TabsTrigger>
          <TabsTrigger value="packages">Packages</TabsTrigger>
          <TabsTrigger value="vault">Vault</TabsTrigger>
        </TabsList>

        <TabsContent value="files" className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle>Files & Directories</CardTitle>
            </CardHeader>
            <CardContent>
              {filesLoading ? (
                <div className="flex items-center justify-center py-8">
                  <LoadingSpinner />
                </div>
              ) : files && files.length > 0 ? (
                <div className="space-y-2">
                  {files.slice(0, 10).map((file, index) => (
                    <div key={index} className="flex items-center justify-between py-2 border-b last:border-0">
                      <div>
                        <p className="font-medium">{file.path}</p>
                        <p className="text-sm text-muted-foreground">
                          {file.type} • {(file.size / 1024).toFixed(1)} KB
                        </p>
                      </div>
                      <Badge variant="outline">{file.type}</Badge>
                    </div>
                  ))}
                  {files.length > 10 && (
                    <p className="text-sm text-muted-foreground text-center pt-4">
                      And {files.length - 10} more files...
                    </p>
                  )}
                </div>
              ) : (
                <p className="text-muted-foreground text-center py-8">No files found</p>
              )}
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="packages" className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle>Installed Packages</CardTitle>
            </CardHeader>
            <CardContent>
              {packagesLoading ? (
                <div className="flex items-center justify-center py-8">
                  <LoadingSpinner />
                </div>
              ) : packages && packages.length > 0 ? (
                <div className="space-y-2">
                  {packages.slice(0, 10).map((pkg, index) => (
                    <div key={index} className="flex items-center justify-between py-2 border-b last:border-0">
                      <div>
                        <p className="font-medium">{pkg.name}</p>
                        <p className="text-sm text-muted-foreground">v{pkg.version}</p>
                      </div>
                      <Badge variant="outline">{pkg.manager}</Badge>
                    </div>
                  ))}
                  {packages.length > 10 && (
                    <p className="text-sm text-muted-foreground text-center pt-4">
                      And {packages.length - 10} more packages...
                    </p>
                  )}
                </div>
              ) : (
                <p className="text-muted-foreground text-center py-8">No packages found</p>
              )}
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="vault" className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle>Vault Entries</CardTitle>
            </CardHeader>
            <CardContent>
              {vaultLoading ? (
                <div className="flex items-center justify-center py-8">
                  <LoadingSpinner />
                </div>
              ) : vaultEntries && vaultEntries.length > 0 ? (
                <div className="space-y-2">
                  {vaultEntries.map((entry) => (
                    <div key={entry.id} className="flex items-center justify-between py-2 border-b last:border-0">
                      <div>
                        <p className="font-medium">{entry.name}</p>
                        <p className="text-sm text-muted-foreground">
                          Created {formatDistanceToNow(new Date(entry.created_at), { addSuffix: true })}
                        </p>
                      </div>
                      <Badge variant="outline">{entry.type}</Badge>
                    </div>
                  ))}
                </div>
              ) : (
                <p className="text-muted-foreground text-center py-8">No vault entries found</p>
              )}
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  )
}