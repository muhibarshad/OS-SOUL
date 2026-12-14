'use client'

import { useState } from 'react'
import { Card, CardContent } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Progress } from '@/components/ui/progress'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from '@/components/ui/sheet'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { MachineCard } from './machine-card'
import { MachineDetailPanel } from './machine-detail-panel'
import { MachineComparison } from './machine-comparison'
import { AddMachineDialog } from './add-machine-dialog'
import { useCurrentMachine, useMachines, useSyncStatus, useTriggerSync } from '@/hooks/use-api'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import Link from 'next/link'
import { RESULT_TOAST } from '@/lib/websocket'
import { motion, AnimatePresence } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { toast } from 'sonner'
import { 
  Monitor, 
  Plus, 
  RefreshCw, 
  Filter,
  GitBranch,
  AlertTriangle,
  CheckCircle,
  Search,
  ArrowUpDown,
  Loader2
} from 'lucide-react'
import type { Machine } from '@/types'

type StatusFilter = 'all' | 'active' | 'stale'
type SortKey = 'hostname' | 'last_sync' | 'os_version'

export function MachinesOverview() {
  const [selectedMachine, setSelectedMachine] = useState<Machine | null>(null)
  const [selectedMachines, setSelectedMachines] = useState<Set<string>>(new Set())
  const [isDetailPanelOpen, setIsDetailPanelOpen] = useState(false)
  const [isComparisonOpen, setIsComparisonOpen] = useState(false)
  const [isAddMachineOpen, setIsAddMachineOpen] = useState(false)
  const [searchQuery, setSearchQuery] = useState('')
  const [statusFilter, setStatusFilter] = useState<StatusFilter>('all')
  const [sortBy, setSortBy] = useState<SortKey>('last_sync')

  const { data: machines, isPending } = useMachines()
  const { data: currentMachine } = useCurrentMachine()
  const { data: syncStatus } = useSyncStatus()
  const triggerSync = useTriggerSync()
  const { operation } = useWebSocketContext()
  const syncOperation = operation?.kind === 'sync' ? operation : null
  const isSyncing = triggerSync.isPending || syncStatus?.state === 'syncing' || !!syncOperation

  const runSync = () =>
    triggerSync.mutate(undefined, {
      onSuccess: (res) => toast.success('Sync completed', { id: RESULT_TOAST.sync, description: res.message }),
      onError: (error) => toast.error('Sync failed', { id: RESULT_TOAST.sync, description: error.message }),
    })

  const handleMachineClick = (machine: Machine) => {
    setSelectedMachine(machine)
    setIsDetailPanelOpen(true)
  }

  const handleMachineSelect = (machineId: string, selected: boolean) => {
    const newSelected = new Set(selectedMachines)
    if (selected) {
      newSelected.add(machineId)
    } else {
      newSelected.delete(machineId)
    }
    setSelectedMachines(newSelected)
  }

  const handleCompareClick = () => {
    if (selectedMachines.size === 2) setIsComparisonOpen(true)
  }

  const isStale = (machine: Machine) => {
    if (!machine.last_sync) return true
    return Date.now() - new Date(machine.last_sync).getTime() > 24 * 60 * 60 * 1000
  }

  const filteredAndSortedMachines = machines
    ?.filter(machine => {
      // Search filter
      if (searchQuery && !machine.hostname.toLowerCase().includes(searchQuery.toLowerCase())) {
        return false
      }
      
      if (statusFilter === 'stale' && !isStale(machine)) return false
      if (statusFilter === 'active' && isStale(machine)) return false
      return true
    })
    ?.sort((a, b) => {
      switch (sortBy) {
        case 'hostname':
          return a.hostname.localeCompare(b.hostname)
        case 'last_sync':
          return new Date(b.last_sync || 0).getTime() - new Date(a.last_sync || 0).getTime()
        case 'os_version':
          return (a.os_version || '').localeCompare(b.os_version || '')
        default:
          return 0
      }
    }) || []

  const outOfSyncMachines = machines?.filter(isStale) || []
  const [compareA, compareB] = Array.from(selectedMachines)

  if (isPending) {
    return (
      <div className="flex items-center justify-center py-12">
        <Loader2 className="h-8 w-8 animate-spin" />
      </div>
    )
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5 }}
      className="space-y-6"
    >
      {/* Git sync status */}
      <Card>
        <CardContent className="pt-6">
          <div className="mb-4 flex flex-wrap items-center justify-between gap-4">
            <div className="flex items-center gap-4">
              <div className="flex items-center gap-2">
                <GitBranch className="h-5 w-5" />
                <h3 className="text-lg font-semibold">Git sync</h3>
              </div>
              {isSyncing && (
                <Badge variant="secondary" className="animate-pulse">
                  <RefreshCw className="mr-1 h-3 w-3 animate-spin" />
                  Syncing
                </Badge>
              )}
              {syncStatus?.state === 'error' && <Badge variant="destructive">Error</Badge>}
            </div>
            <Button onClick={runSync} disabled={isSyncing || syncStatus?.configured === false}>
              {isSyncing ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <RefreshCw className="mr-2 h-4 w-4" />}
              Sync now
            </Button>
          </div>

          {syncStatus && !syncStatus.configured ? (
            <p className="text-sm text-muted-foreground">
              No git remote configured. Set one in{' '}
              <Link href="/settings" className="underline">
                Settings
              </Link>{' '}
              to share snapshots between machines.
            </p>
          ) : syncStatus ? (
            <div className="grid grid-cols-2 gap-4 text-sm md:grid-cols-4">
              <div className="col-span-2 min-w-0">
                <p className="text-muted-foreground">Remote</p>
                <p className="truncate font-mono text-xs">{syncStatus.remote_url}</p>
              </div>
              <div>
                <p className="text-muted-foreground">Last sync</p>
                <p>{syncStatus.last_sync ? formatDistanceToNow(new Date(syncStatus.last_sync), { addSuffix: true }) : 'Never'}</p>
              </div>
              <div>
                <p className="text-muted-foreground">Ahead / behind</p>
                <p>
                  {syncStatus.ahead} / {syncStatus.behind}
                </p>
              </div>
            </div>
          ) : null}

          {syncOperation && (
            <div className="mt-4 space-y-2">
              <div className="flex justify-between text-sm">
                <span>{syncOperation.stage}</span>
                <span>{Math.round(syncOperation.progress)}%</span>
              </div>
              <Progress value={syncOperation.progress} />
            </div>
          )}

          {syncStatus?.last_error && (
            <p className="mt-4 text-sm text-red-600">{syncStatus.last_error}</p>
          )}

          {outOfSyncMachines.length > 0 && (
            <div className="mt-4 rounded-lg border border-amber-200 bg-amber-50 p-3 dark:border-amber-800 dark:bg-amber-900/20">
              <div className="flex items-center gap-2 text-amber-800 dark:text-amber-200">
                <AlertTriangle className="h-4 w-4" />
                <span className="font-medium">
                  {outOfSyncMachines.length} machine{outOfSyncMachines.length > 1 ? 's' : ''} not synced in the last 24 hours
                </span>
              </div>
            </div>
          )}
        </CardContent>
      </Card>

      {/* Filters and Controls */}
      <div className="flex flex-col sm:flex-row gap-4 items-start sm:items-center justify-between">
        <div className="flex flex-col sm:flex-row gap-4 items-start sm:items-center">
          <div className="relative">
            <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-muted-foreground" />
            <Input
              placeholder="Search machines..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="pl-10 w-64"
            />
          </div>
          
          <Select value={statusFilter} onValueChange={(value) => setStatusFilter(value as StatusFilter)}>
            <SelectTrigger className="w-40">
              <Filter className="h-4 w-4 mr-2" />
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">All machines</SelectItem>
              <SelectItem value="active">Synced in 24h</SelectItem>
              <SelectItem value="stale">Not synced in 24h</SelectItem>
            </SelectContent>
          </Select>

          <Select value={sortBy} onValueChange={(value) => setSortBy(value as SortKey)}>
            <SelectTrigger className="w-40">
              <ArrowUpDown className="h-4 w-4 mr-2" />
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="last_sync">Last Sync</SelectItem>
              <SelectItem value="hostname">Hostname</SelectItem>
              <SelectItem value="os_version">OS Version</SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div className="flex gap-2">
          {selectedMachines.size > 0 && (
            <Button variant="outline" onClick={handleCompareClick} disabled={selectedMachines.size !== 2}>
              {selectedMachines.size === 2 ? 'Compare 2 machines' : 'Select 2 machines to compare'}
            </Button>
          )}
          <Button onClick={() => setIsAddMachineOpen(true)}>
            <Plus className="h-4 w-4 mr-2" />
            Add Machine
          </Button>
        </div>
      </div>

      {/* Stats Cards */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <Card>
          <CardContent className="pt-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-muted-foreground">Total Machines</p>
                <p className="text-2xl font-bold">{machines?.length || 0}</p>
              </div>
              <Monitor className="h-8 w-8 text-muted-foreground" />
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardContent className="pt-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-muted-foreground">Synced in 24h</p>
                <p className="text-2xl font-bold text-green-600">{(machines?.length || 0) - outOfSyncMachines.length}</p>
              </div>
              <CheckCircle className="h-8 w-8 text-green-600" />
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardContent className="pt-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-muted-foreground">Not synced in 24h</p>
                <p className="text-2xl font-bold text-amber-600">{outOfSyncMachines.length}</p>
              </div>
              <AlertTriangle className="h-8 w-8 text-amber-600" />
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardContent className="pt-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-muted-foreground">Snapshots</p>
                <p className="text-2xl font-bold text-blue-600">
                  {machines?.reduce((n, m) => n + m.snapshot_count, 0) || 0}
                </p>
              </div>
              <RefreshCw className="h-8 w-8 text-blue-600" />
            </div>
          </CardContent>
        </Card>
      </div>

      {/* Machines Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
        <AnimatePresence>
          {filteredAndSortedMachines.map((machine) => (
            <MachineCard
              key={machine.id}
              machine={machine}
              isCurrentMachine={currentMachine?.id === machine.id}
              isSelected={selectedMachines.has(machine.id)}
              onSelect={(selected) => handleMachineSelect(machine.id, selected)}
              onClick={() => handleMachineClick(machine)}
              onSync={runSync}
            />
          ))}
        </AnimatePresence>

        {/* Add Machine Card */}
        <motion.div
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ duration: 0.3 }}
        >
          <Card 
            className="border-dashed border-2 hover:border-primary/50 transition-colors cursor-pointer h-full min-h-[200px] flex items-center justify-center"
            onClick={() => setIsAddMachineOpen(true)}
          >
            <CardContent className="text-center">
              <Plus className="h-12 w-12 mx-auto mb-4 text-muted-foreground" />
              <p className="font-medium">Add New Machine</p>
              <p className="text-sm text-muted-foreground">How to connect another device</p>
            </CardContent>
          </Card>
        </motion.div>
      </div>

      {filteredAndSortedMachines.length === 0 && machines && machines.length > 0 && (
        <div className="text-center py-12">
          <Monitor className="h-12 w-12 mx-auto mb-4 text-muted-foreground" />
          <p className="text-lg font-medium">No machines match your filters</p>
          <p className="text-muted-foreground">Try adjusting your search or filter criteria</p>
        </div>
      )}

      {/* Machine Detail Panel */}
      <Sheet open={isDetailPanelOpen} onOpenChange={setIsDetailPanelOpen}>
        <SheetContent className="w-full sm:max-w-2xl">
          <SheetHeader>
            <SheetTitle className="flex items-center gap-2">
              <Monitor className="h-5 w-5" />
              {selectedMachine?.hostname}
              {currentMachine?.id === selectedMachine?.id && (
                <Badge variant="secondary">This Machine</Badge>
              )}
            </SheetTitle>
            <SheetDescription>
              Snapshots and packages captured on this machine
            </SheetDescription>
          </SheetHeader>
          
          {selectedMachine && (
            <MachineDetailPanel
              machine={selectedMachine}
              onSync={runSync}
              isSyncing={isSyncing}
              isCurrentMachine={currentMachine?.id === selectedMachine.id}
            />
          )}
        </SheetContent>
      </Sheet>

      {/* Machine Comparison Dialog */}
      <Dialog open={isComparisonOpen} onOpenChange={setIsComparisonOpen}>
        <DialogContent className="max-w-6xl max-h-[80vh] overflow-y-auto">
          <DialogHeader>
            <DialogTitle>Machine Comparison</DialogTitle>
            <DialogDescription>
              Packages in the latest snapshot of each machine
            </DialogDescription>
          </DialogHeader>
          
          {compareA && compareB && <MachineComparison machineA={compareA} machineB={compareB} />}
        </DialogContent>
      </Dialog>

      {/* Add Machine Dialog */}
      <AddMachineDialog
        open={isAddMachineOpen}
        onOpenChange={setIsAddMachineOpen}
      />
    </motion.div>
  )
}