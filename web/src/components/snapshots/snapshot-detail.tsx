'use client'

import { useMemo, useState } from 'react'
import { useRouter } from 'next/navigation'
import Link from 'next/link'
import { formatDistanceToNow, format } from 'date-fns'
import { toast } from 'sonner'
import { ArrowLeft, ChevronRight, File, FileText, Folder, FolderOpen, RotateCcw, Trash2 } from 'lucide-react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { Skeleton } from '@/components/ui/skeleton'
import { StatusBadge } from '@/components/shared/status-badge'
import { LoadingSpinner } from '@/components/shared/loading-spinner'
import { RestorePanel } from '@/components/snapshots/restore-panel'
import { useDeleteSnapshot, useFileTree, usePackages, useSnapshot } from '@/hooks/use-api'
import type { FileTreeNode } from '@/types'

interface SnapshotDetailProps {
  snapshotId: string
}

function TreeRow({ node, depth, snapshotId }: { node: FileTreeNode; depth: number; snapshotId: string }) {
  const [open, setOpen] = useState(depth < 1)
  const isDir = node.type === 'directory'
  return (
    <>
      <div
        className="flex items-center gap-2 rounded px-2 py-1 text-sm hover:bg-muted/60"
        style={{ paddingLeft: depth * 16 + 8 }}
      >
        {isDir ? (
          <button type="button" className="flex items-center gap-1" onClick={() => setOpen(!open)}>
            <ChevronRight className={`h-3 w-3 transition-transform ${open ? 'rotate-90' : ''}`} />
            {open ? <FolderOpen className="h-4 w-4 text-blue-500" /> : <Folder className="h-4 w-4 text-blue-500" />}
            <span className="font-medium">{node.name}</span>
          </button>
        ) : (
          <Link
            href={`/files?snapshot=${encodeURIComponent(snapshotId)}&path=${encodeURIComponent(node.path)}`}
            className="flex items-center gap-1 pl-4 hover:underline"
          >
            <File className="h-4 w-4 text-muted-foreground" />
            <span className="font-mono text-xs">{node.name}</span>
          </Link>
        )}
        <span className="ml-auto text-xs text-muted-foreground">
          {isDir ? `${node.file_count ?? node.children?.length ?? 0} files` : node.size !== undefined ? `${(node.size / 1024).toFixed(1)} KB` : ''}
        </span>
      </div>
      {isDir && open && node.children?.map((c) => <TreeRow key={c.path} node={c} depth={depth + 1} snapshotId={snapshotId} />)}
    </>
  )
}

export function SnapshotDetail({ snapshotId }: SnapshotDetailProps) {
  const router = useRouter()
  const { data: snapshot, isPending, error } = useSnapshot(snapshotId)
  const { data: tree, isPending: treePending } = useFileTree(snapshotId)
  const { data: packages, isPending: packagesPending } = usePackages({ snapshot_id: snapshotId })
  const deleteSnapshot = useDeleteSnapshot()
  const [pkgSearch, setPkgSearch] = useState('')

  const filteredPackages = useMemo(() => {
    const q = pkgSearch.trim().toLowerCase()
    return (packages ?? []).filter((p) => !q || p.name.toLowerCase().includes(q) || p.manager.includes(q))
  }, [packages, pkgSearch])

  const handleDelete = () => {
    if (!snapshot) return
    if (!confirm(`Delete snapshot "${snapshot.message || snapshot.id.slice(0, 8)}"? This cannot be undone.`)) return
    deleteSnapshot.mutate(snapshot.id, {
      onSuccess: () => {
        toast.success('Snapshot deleted')
        router.push('/snapshots')
      },
      onError: (e) => toast.error('Failed to delete snapshot', { description: e.message }),
    })
  }

  if (isPending) {
    return (
      <div className="space-y-6">
        <div className="flex items-center gap-4">
          <Skeleton className="h-8 w-8" />
          <Skeleton className="h-8 w-48" />
        </div>
        <div className="grid gap-6 md:grid-cols-4">
          {Array.from({ length: 4 }).map((_, i) => (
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
        <Button variant="ghost" size="sm" asChild>
          <Link href="/snapshots">
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Snapshots
          </Link>
        </Button>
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
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-4">
          <Button variant="ghost" size="sm" asChild>
            <Link href="/snapshots">
              <ArrowLeft className="h-4 w-4 mr-2" />
              Back
            </Link>
          </Button>
          <div>
            <h1 className="text-3xl font-bold tracking-tight">
              {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
            </h1>
            <p className="text-muted-foreground">
              {snapshot.machine_name} · created {formatDistanceToNow(new Date(snapshot.timestamp), { addSuffix: true })} on{' '}
              {format(new Date(snapshot.timestamp), 'PPP')}
            </p>
          </div>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" size="sm" asChild>
            <Link href={`/files?snapshot=${encodeURIComponent(snapshot.id)}`}>
              <FileText className="h-4 w-4 mr-2" />
              Open in file browser
            </Link>
          </Button>
          <Button variant="outline" size="sm" onClick={handleDelete} disabled={deleteSnapshot.isPending}>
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
          <CardContent className="flex gap-2">
            <StatusBadge status={snapshot.status} />
            <StatusBadge status={snapshot.sync_status} />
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
            <div className="text-2xl font-bold">{((snapshot.size || 0) / 1024 / 1024).toFixed(1)} MB</div>
          </CardContent>
        </Card>
      </div>

      <Tabs defaultValue="files" className="space-y-4">
        <TabsList>
          <TabsTrigger value="files">Files</TabsTrigger>
          <TabsTrigger value="packages">Packages</TabsTrigger>
          <TabsTrigger value="restore">
            <RotateCcw className="mr-1 h-3 w-3" />
            Restore
          </TabsTrigger>
        </TabsList>

        <TabsContent value="files">
          <Card>
            <CardHeader>
              <CardTitle>Captured files</CardTitle>
            </CardHeader>
            <CardContent>
              {treePending ? (
                <div className="flex items-center justify-center py-8">
                  <LoadingSpinner />
                </div>
              ) : tree && tree.length > 0 ? (
                <div className="max-h-[480px] overflow-auto">
                  {tree.map((n) => (
                    <TreeRow key={n.path} node={n} depth={0} snapshotId={snapshot.id} />
                  ))}
                </div>
              ) : (
                <p className="py-8 text-center text-muted-foreground">No files in this snapshot</p>
              )}
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="packages">
          <Card>
            <CardHeader className="flex flex-row items-center justify-between gap-4 space-y-0">
              <CardTitle>Packages ({packages?.length ?? 0})</CardTitle>
              <Input
                placeholder="Filter packages..."
                value={pkgSearch}
                onChange={(e) => setPkgSearch(e.target.value)}
                className="max-w-xs"
              />
            </CardHeader>
            <CardContent>
              {packagesPending ? (
                <div className="flex items-center justify-center py-8">
                  <LoadingSpinner />
                </div>
              ) : filteredPackages.length > 0 ? (
                <div className="max-h-[480px] divide-y overflow-auto">
                  {filteredPackages.map((pkg) => (
                    <div key={`${pkg.manager}:${pkg.name}`} className="flex items-center justify-between py-2">
                      <div>
                        <p className="font-medium">{pkg.name}</p>
                        <p className="text-sm text-muted-foreground">
                          {pkg.version}
                          {pkg.description ? ` · ${pkg.description}` : ''}
                        </p>
                      </div>
                      <Badge variant="outline">{pkg.manager}</Badge>
                    </div>
                  ))}
                </div>
              ) : (
                <p className="py-8 text-center text-muted-foreground">No packages found</p>
              )}
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="restore">
          <Card>
            <CardHeader>
              <CardTitle>Restore onto this machine</CardTitle>
            </CardHeader>
            <CardContent>
              <RestorePanel
                snapshotId={snapshot.id}
                snapshotLabel={snapshot.message || `snapshot ${snapshot.id.slice(0, 8)}`}
              />
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  )
}
