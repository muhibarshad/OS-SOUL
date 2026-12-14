'use client'

import { useMemo, useState } from 'react'
import Link from 'next/link'
import { motion } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { ExternalLink, Loader2, Package, Search } from 'lucide-react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { ScrollArea } from '@/components/ui/scroll-area'
import { usePackageDetail, usePackageStats, usePackages } from '@/hooks/use-api'
import type { Package as PackageType } from '@/types'

function PackageDetailDialog({ pkg, onClose }: { pkg: PackageType | null; onClose: () => void }) {
  const { data, isPending, error } = usePackageDetail(pkg?.manager, pkg?.name)
  const links = data
    ? Object.entries(data.external_links).filter((entry): entry is [string, string] => !!entry[1] && /^https?:\/\//.test(entry[1]))
    : []

  return (
    <Dialog open={!!pkg} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Package className="h-5 w-5" />
            {pkg?.name}
            <Badge variant="outline">{pkg?.manager}</Badge>
          </DialogTitle>
          <DialogDescription>{data?.description || pkg?.description || `Version ${pkg?.version}`}</DialogDescription>
        </DialogHeader>
        {isPending ? (
          <div className="flex justify-center py-6">
            <Loader2 className="h-6 w-6 animate-spin" />
          </div>
        ) : error || !data ? (
          <p className="text-sm text-muted-foreground">Could not load details: {error?.message}</p>
        ) : (
          <div className="space-y-4 text-sm">
            <div className="grid grid-cols-2 gap-3">
              <div>
                <p className="text-muted-foreground">Installed version</p>
                <p className="font-mono">{data.version}</p>
              </div>
              <div>
                <p className="text-muted-foreground">Installed as</p>
                <p>{data.installation_type}</p>
              </div>
              {data.license && (
                <div>
                  <p className="text-muted-foreground">License</p>
                  <p>{data.license}</p>
                </div>
              )}
              {!!data.dependencies?.length && (
                <div>
                  <p className="text-muted-foreground">Dependencies</p>
                  <p>{data.dependencies.length}</p>
                </div>
              )}
            </div>
            {data.version_history.length > 0 && (
              <div>
                <p className="mb-2 font-medium">Version history</p>
                <ScrollArea className="h-40">
                  <div className="divide-y pr-3">
                    {data.version_history.map((v) => (
                      <div key={`${v.snapshot_id}:${v.version}`} className="flex items-center justify-between py-1.5">
                        <span className="font-mono">{v.version}</span>
                        <Link href={`/snapshots/${v.snapshot_id}`} className="text-xs text-muted-foreground hover:underline">
                          {formatDistanceToNow(new Date(v.timestamp), { addSuffix: true })}
                        </Link>
                      </div>
                    ))}
                  </div>
                </ScrollArea>
              </div>
            )}
            {links.length > 0 && (
              <div className="flex flex-wrap gap-2">
                {links.map(([kind, href]) => (
                  <a
                    key={kind}
                    href={href}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="inline-flex items-center gap-1 rounded border px-2 py-1 text-xs hover:bg-muted"
                  >
                    <ExternalLink className="h-3 w-3" />
                    {kind.replace('_', ' ')}
                  </a>
                ))}
              </div>
            )}
          </div>
        )}
      </DialogContent>
    </Dialog>
  )
}

export default function PackagesPage() {
  const [manager, setManager] = useState('all')
  const [search, setSearch] = useState('')
  const [selected, setSelected] = useState<PackageType | null>(null)
  const { data: stats } = usePackageStats()
  const { data: packages, isPending, error } = usePackages({ manager: manager === 'all' ? undefined : manager })

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase()
    return (packages ?? []).filter((p) => !q || p.name.toLowerCase().includes(q) || p.description?.toLowerCase().includes(q))
  }, [packages, search])

  const managers = Object.entries(stats?.by_manager ?? {}).sort((a, b) => b[1] - a[1])

  return (
    <DashboardLayout>
      <motion.div initial={{ opacity: 0 }} animate={{ opacity: 1 }} className="space-y-6">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Packages</h1>
          <p className="text-muted-foreground">Packages in this machine&apos;s latest snapshot, across every package manager</p>
        </div>

        <div className="grid grid-cols-2 gap-4 md:grid-cols-4 lg:grid-cols-7">
          <Card>
            <CardContent className="pt-6">
              <p className="text-2xl font-bold">{stats?.total_packages ?? '–'}</p>
              <p className="text-xs text-muted-foreground">Total</p>
            </CardContent>
          </Card>
          {managers.map(([m, count]) => (
            <Card
              key={m}
              className={`cursor-pointer transition-colors hover:border-primary/50 ${manager === m ? 'ring-2 ring-primary' : ''}`}
              onClick={() => setManager(manager === m ? 'all' : m)}
            >
              <CardContent className="pt-6">
                <p className="text-2xl font-bold">{count}</p>
                <p className="text-xs text-muted-foreground">{m}</p>
              </CardContent>
            </Card>
          ))}
        </div>

        <Card>
          <CardHeader className="flex flex-col gap-3 space-y-0 md:flex-row md:items-center md:justify-between">
            <CardTitle>
              {filtered.length} package{filtered.length === 1 ? '' : 's'}
            </CardTitle>
            <div className="flex gap-2">
              <div className="relative">
                <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                <Input placeholder="Search packages..." value={search} onChange={(e) => setSearch(e.target.value)} className="w-64 pl-9" />
              </div>
              <Select value={manager} onValueChange={setManager}>
                <SelectTrigger className="w-36">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">All managers</SelectItem>
                  {managers.map(([m]) => (
                    <SelectItem key={m} value={m}>
                      {m}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          </CardHeader>
          <CardContent>
            {isPending ? (
              <div className="flex justify-center py-10">
                <Loader2 className="h-6 w-6 animate-spin" />
              </div>
            ) : error ? (
              <p className="py-10 text-center text-sm text-muted-foreground">Could not load packages: {error.message}</p>
            ) : filtered.length === 0 ? (
              <p className="py-10 text-center text-sm text-muted-foreground">No packages match.</p>
            ) : (
              <div className="divide-y">
                {filtered.slice(0, 300).map((p) => (
                  <button
                    type="button"
                    key={`${p.manager}:${p.name}`}
                    onClick={() => setSelected(p)}
                    className="flex w-full items-center justify-between gap-4 px-2 py-2 text-left hover:bg-muted/50"
                  >
                    <div className="min-w-0">
                      <p className="truncate font-medium">{p.name}</p>
                      {p.description && <p className="truncate text-xs text-muted-foreground">{p.description}</p>}
                    </div>
                    <div className="flex shrink-0 items-center gap-2">
                      <span className="font-mono text-xs text-muted-foreground">{p.version}</span>
                      <Badge variant="outline">{p.manager}</Badge>
                    </div>
                  </button>
                ))}
                {filtered.length > 300 && (
                  <p className="pt-3 text-center text-xs text-muted-foreground">
                    Showing 300 of {filtered.length}. Narrow the search to see more.
                  </p>
                )}
              </div>
            )}
          </CardContent>
        </Card>
      </motion.div>
      <PackageDetailDialog pkg={selected} onClose={() => setSelected(null)} />
    </DashboardLayout>
  )
}
