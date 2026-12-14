'use client'

import { motion } from 'framer-motion'
import { AlertTriangle, ArrowLeftRight, Equal, Loader2, Monitor, Plus } from 'lucide-react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { ScrollArea } from '@/components/ui/scroll-area'
import { useMachineComparison } from '@/hooks/use-api'
import type { Machine, Package as PackageType } from '@/types'

interface MachineComparisonProps {
  machineA: string
  machineB: string
}

function PackageList({ packages, empty }: { packages: PackageType[]; empty: string }) {
  if (packages.length === 0) return <p className="py-4 text-center text-sm text-muted-foreground">{empty}</p>
  return (
    <ScrollArea className="h-64">
      <div className="space-y-1 pr-3">
        {packages.map((pkg) => (
          <div key={`${pkg.manager}:${pkg.name}`} className="flex items-center justify-between rounded border p-2">
            <div>
              <p className="text-sm font-medium">{pkg.name}</p>
              <p className="text-xs text-muted-foreground">{pkg.version}</p>
            </div>
            <Badge variant="outline" className="text-xs">
              {pkg.manager}
            </Badge>
          </div>
        ))}
      </div>
    </ScrollArea>
  )
}

function MachineSummary({ machine }: { machine: Machine }) {
  return (
    <Card>
      <CardHeader className="pb-3">
        <div className="flex items-center gap-2">
          <Monitor className="h-5 w-5" />
          <CardTitle className="text-lg">{machine.hostname}</CardTitle>
        </div>
      </CardHeader>
      <CardContent className="space-y-1 text-sm">
        <div className="flex justify-between">
          <span className="text-muted-foreground">OS</span>
          <span>{machine.os_version || machine.os}</span>
        </div>
        <div className="flex justify-between">
          <span className="text-muted-foreground">Arch</span>
          <span>{machine.arch}</span>
        </div>
        <div className="flex justify-between">
          <span className="text-muted-foreground">Snapshots</span>
          <span>{machine.snapshot_count}</span>
        </div>
      </CardContent>
    </Card>
  )
}

/** Package comparison of the latest snapshots of two machines (GET /machines/compare). */
export function MachineComparison({ machineA, machineB }: MachineComparisonProps) {
  const { data, isPending, error } = useMachineComparison(machineA, machineB)

  if (isPending) {
    return (
      <div className="flex items-center justify-center py-12">
        <Loader2 className="h-8 w-8 animate-spin" />
      </div>
    )
  }

  if (error || !data) {
    return (
      <div className="py-12 text-center text-muted-foreground">
        <AlertTriangle className="mx-auto mb-4 h-12 w-12 opacity-50" />
        <p>Unable to compare these machines</p>
        <p className="text-sm">{error?.message}</p>
      </div>
    )
  }

  return (
    <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} className="space-y-6">
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <MachineSummary machine={data.machine_a} />
        <MachineSummary machine={data.machine_b} />
      </div>

      <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
        <Stat label="Same packages" value={data.common_count} />
        <Stat label={`Only on ${data.machine_a.hostname}`} value={data.only_in_a.length} />
        <Stat label={`Only on ${data.machine_b.hostname}`} value={data.only_in_b.length} />
        <Stat label="Different versions" value={data.version_differences.length} />
      </div>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2 text-base">
              <Plus className="h-4 w-4 text-green-600" />
              Only on {data.machine_a.hostname}
            </CardTitle>
          </CardHeader>
          <CardContent>
            <PackageList packages={data.only_in_a} empty="Nothing unique" />
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2 text-base">
              <Plus className="h-4 w-4 text-blue-600" />
              Only on {data.machine_b.hostname}
            </CardTitle>
          </CardHeader>
          <CardContent>
            <PackageList packages={data.only_in_b} empty="Nothing unique" />
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2 text-base">
              <ArrowLeftRight className="h-4 w-4 text-amber-600" />
              Version differences
            </CardTitle>
          </CardHeader>
          <CardContent>
            {data.version_differences.length === 0 ? (
              <p className="flex items-center justify-center gap-2 py-4 text-sm text-muted-foreground">
                <Equal className="h-4 w-4" /> All shared packages match
              </p>
            ) : (
              <ScrollArea className="h-64">
                <div className="space-y-1 pr-3">
                  {data.version_differences.map((d) => (
                    <div key={`${d.manager}:${d.name}`} className="rounded border p-2 text-sm">
                      <div className="flex items-center justify-between">
                        <span className="font-medium">{d.name}</span>
                        <Badge variant="outline" className="text-xs">
                          {d.manager}
                        </Badge>
                      </div>
                      <p className="font-mono text-xs text-muted-foreground">
                        {d.version_a} → {d.version_b}
                      </p>
                    </div>
                  ))}
                </div>
              </ScrollArea>
            )}
          </CardContent>
        </Card>
      </div>
    </motion.div>
  )
}

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <Card>
      <CardContent className="pt-6 text-center">
        <p className="text-2xl font-bold">{value}</p>
        <p className="truncate text-xs text-muted-foreground" title={label}>
          {label}
        </p>
      </CardContent>
    </Card>
  )
}
