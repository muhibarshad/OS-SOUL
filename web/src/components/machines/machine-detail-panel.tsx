'use client'

import { useMemo, useState } from 'react'
import Link from 'next/link'
import { motion } from 'framer-motion'
import { format, formatDistanceToNow } from 'date-fns'
import { Copy, ExternalLink, HardDrive, Loader2, Monitor, Package, RefreshCw } from 'lucide-react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { useMachinePackages, useMachineSnapshots } from '@/hooks/use-api'
import { toast } from 'sonner'
import type { Machine } from '@/types'

interface MachineDetailPanelProps {
  machine: Machine
  onSync: () => void
  isSyncing: boolean
  isCurrentMachine: boolean
}

export function MachineDetailPanel({ machine, onSync, isSyncing, isCurrentMachine }: MachineDetailPanelProps) {
  const { data: snapshots, isPending: snapshotsPending } = useMachineSnapshots(machine.id)
  const { data: packages, isPending: packagesPending } = useMachinePackages(machine.id)
  const [search, setSearch] = useState('')

  const byManager = useMemo(() => {
    const counts: Record<string, number> = {}
    for (const p of packages ?? []) counts[p.manager] = (counts[p.manager] ?? 0) + 1
    return Object.entries(counts).sort((a, b) => b[1] - a[1])
  }, [packages])

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase()
    return (packages ?? []).filter((p) => !q || p.name.toLowerCase().includes(q))
  }, [packages, search])

  const copyMachineId = async () => {
    try {
      await navigator.clipboard.writeText(machine.id)
      toast.success('Machine ID copied')
    } catch {
      toast.error('Could not copy to the clipboard')
    }
  }

  return (
    <motion.div initial={{ opacity: 0, x: 20 }} animate={{ opacity: 1, x: 0 }} transition={{ duration: 0.3 }} className="mt-6 space-y-6">
      <Card>
        <CardHeader>
          <div className="flex items-center gap-3">
            <Monitor className="h-6 w-6" />
            <div>
              <CardTitle className="text-xl">{machine.hostname}</CardTitle>
              <p className="text-sm text-muted-foreground">
                {machine.os_version || machine.os} · {machine.arch}
                {machine.kernel_version ? ` · kernel ${machine.kernel_version}` : ''}
              </p>
            </div>
            {isCurrentMachine && (
              <Badge variant="secondary" className="ml-auto">
                This machine
              </Badge>
            )}
          </div>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid grid-cols-2 gap-4 text-sm">
            <div>
              <p className="font-medium text-muted-foreground">Machine ID</p>
              <div className="mt-1 flex items-center gap-1">
                <code className="truncate rounded bg-muted px-2 py-1 text-xs">{machine.id}</code>
                <Button variant="ghost" size="sm" onClick={copyMachineId}>
                  <Copy className="h-3 w-3" />
                </Button>
              </div>
            </div>
            <div>
              <p className="font-medium text-muted-foreground">Last seen</p>
              <p className="mt-1">{formatDistanceToNow(new Date(machine.last_seen), { addSuffix: true })}</p>
            </div>
            <div>
              <p className="font-medium text-muted-foreground">Last sync</p>
              <p className="mt-1">
                {machine.last_sync ? formatDistanceToNow(new Date(machine.last_sync), { addSuffix: true }) : 'Never'}
              </p>
            </div>
            <div>
              <p className="font-medium text-muted-foreground">Snapshots / packages</p>
              <p className="mt-1">
                {machine.snapshot_count} / {machine.package_count ?? packages?.length ?? 0}
              </p>
            </div>
          </div>
          <div className="flex items-center gap-3 border-t pt-4">
            <Button onClick={onSync} disabled={isSyncing}>
              {isSyncing ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <RefreshCw className="mr-2 h-4 w-4" />}
              Sync repository
            </Button>
            <p className="text-xs text-muted-foreground">
              Sync pushes this machine&apos;s snapshots and pulls everyone else&apos;s from the shared git remote.
            </p>
          </div>
        </CardContent>
      </Card>

      <Tabs defaultValue="snapshots">
        <TabsList className="grid w-full grid-cols-2">
          <TabsTrigger value="snapshots">Snapshots</TabsTrigger>
          <TabsTrigger value="packages">Packages</TabsTrigger>
        </TabsList>

        <TabsContent value="snapshots">
          <Card>
            <CardContent className="pt-6">
              {snapshotsPending ? (
                <div className="flex justify-center py-8">
                  <Loader2 className="h-6 w-6 animate-spin" />
                </div>
              ) : snapshots && snapshots.length > 0 ? (
                <ScrollArea className="h-72">
                  <div className="space-y-2 pr-3">
                    {snapshots.map((snapshot) => (
                      <div key={snapshot.id} className="flex items-center justify-between rounded-lg border p-3">
                        <div>
                          <p className="font-medium">{snapshot.message || 'Unnamed snapshot'}</p>
                          <div className="flex gap-4 text-sm text-muted-foreground">
                            <span>{format(new Date(snapshot.timestamp), 'MMM d, yyyy HH:mm')}</span>
                            <span>{snapshot.file_count} files</span>
                            <span>{snapshot.package_count} packages</span>
                          </div>
                        </div>
                        <Button variant="ghost" size="sm" asChild>
                          <Link href={`/snapshots/${snapshot.id}`} aria-label="Open snapshot">
                            <ExternalLink className="h-4 w-4" />
                          </Link>
                        </Button>
                      </div>
                    ))}
                  </div>
                </ScrollArea>
              ) : (
                <div className="py-8 text-center text-muted-foreground">
                  <HardDrive className="mx-auto mb-4 h-12 w-12 opacity-50" />
                  <p>No snapshots from this machine</p>
                </div>
              )}
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="packages">
          <Card>
            <CardContent className="space-y-3 pt-6">
              <div className="flex flex-wrap gap-1">
                {byManager.map(([manager, count]) => (
                  <Badge key={manager} variant="outline">
                    {manager}: {count}
                  </Badge>
                ))}
              </div>
              <Input placeholder="Filter packages..." value={search} onChange={(e) => setSearch(e.target.value)} />
              {packagesPending ? (
                <div className="flex justify-center py-8">
                  <Loader2 className="h-6 w-6 animate-spin" />
                </div>
              ) : filtered.length > 0 ? (
                <ScrollArea className="h-72">
                  <div className="divide-y pr-3">
                    {filtered.map((pkg) => (
                      <div key={`${pkg.manager}:${pkg.name}`} className="flex items-center justify-between py-2 text-sm">
                        <span className="font-medium">{pkg.name}</span>
                        <span className="flex items-center gap-2 text-muted-foreground">
                          {pkg.version}
                          <Badge variant="outline">{pkg.manager}</Badge>
                        </span>
                      </div>
                    ))}
                  </div>
                </ScrollArea>
              ) : (
                <div className="py-8 text-center text-muted-foreground">
                  <Package className="mx-auto mb-4 h-12 w-12 opacity-50" />
                  <p>No packages found</p>
                </div>
              )}
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </motion.div>
  )
}
