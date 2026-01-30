'use client'

import { useState } from 'react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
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
import { useMachines } from '@/hooks/use-api'
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { udsClient } from '@/lib/api'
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
  Clock,
  Search,
  ArrowUpDown,
  Loader2
} from 'lucide-react'
import type { Machine } from '@/types'

export function MachinesOverview() {
  const [selectedMachine, setSelectedMachine] = useState<Machine | null>(null)
  const [selectedMachines, setSelectedMachines] = useState<Set<string>>(new Set())
  const [isDetailPanelOpen, setIsDetailPanelOpen] = useState(false)
  const [isComparisonOpen, setIsComparisonOpen] = useState(false)
  const [isAddMachineOpen, setIsAddMachineOpen] = useState(false)
  const [searchQuery, setSearchQuery] = useState('')
  const [statusFilter, setStatusFilter] = useState<'all' | 'active' | 'inactive' | 'syncing'>('all')
  const [sortBy, setSortBy] = useState<'hostname' | 'last_sync' | 'os_version'>('last_sync')

  const queryClient = useQueryClient()

  const { data: machines, isLoading } = useMachines()
  const { data: currentMachine } = useQuery({
    queryKey: ['current-machine'],
    queryFn: () => udsClient.getCurrentMachine(),
  })
  const { data: syncStatus } = useQuery({
    queryKey: ['multi-machine-sync-status'],
    queryFn: () => udsClient.getMultiMachineSyncStatus(),
    refetchInterval: 5000,
  })

  const syncAllMutation = useMutation({
    mutationFn: () => udsClient.syncAllMachines(),
    onSuccess: () => {
      toast.success('Sync started for all machines')
      queryClient.invalidateQueries({ queryKey: ['machines'] })
      queryClient.invalidateQueries({ queryKey: ['multi-machine-sync-status'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to start sync', {
        description: error.message,
      })
    },
  })

  const syncMachineMutation = useMutation({
    mutationFn: (machineId: string) => udsClient.syncMachine(machineId),
    onSuccess: () => {
      toast.success('Machine sync started')
      queryClient.invalidateQueries({ queryKey: ['machines'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to start machine sync', {
        description: error.message,
      })
    },
  })

  const removeMachineMutation = useMutation({
    mutationFn: (machineId: string) => udsClient.removeMachine(machineId),
    onSuccess: () => {
      toast.success('Machine removed successfully')
      queryClient.invalidateQueries({ queryKey: ['machines'] })
      setIsDetailPanelOpen(false)
      setSelectedMachine(null)
    },
    onError: (error: Error) => {
      toast.error('Failed to remove machine', {
        description: error.message,
      })
    },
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
    if (selectedMachines.size >= 2) {
      setIsComparisonOpen(true)
    }
  }

  const filteredAndSortedMachines = machines
    ?.filter(machine => {
      // Search filter
      if (searchQuery && !machine.hostname.toLowerCase().includes(searchQuery.toLowerCase())) {
        return false
      }
      
      // Status filter
      if (statusFilter !== 'all') {
        const now = new Date()
        const lastSeen = new Date(machine.last_seen)
        const minutesSinceLastSeen = (now.getTime() - lastSeen.getTime()) / (1000 * 60)
        
        const isActive = minutesSinceLastSeen < 5
        const isSyncing = machine.sync_status === 'syncing'
        
        if (statusFilter === 'active' && !isActive) return false
        if (statusFilter === 'inactive' && isActive) return false
        if (statusFilter === 'syncing' && !isSyncing) return false
      }
      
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

  const activeMachines = machines?.filter(machine => {
    const now = new Date()
    const lastSeen = new Date(machine.last_seen)
    const minutesSinceLastSeen = (now.getTime() - lastSeen.getTime()) / (1000 * 60)
    return minutesSinceLastSeen < 5
  }) || []

  const outOfSyncMachines = machines?.filter(machine => {
    const now = new Date()
    const lastSync = machine.last_sync ? new Date(machine.last_sync) : null
    if (!lastSync) return true
    const hoursSinceLastSync = (now.getTime() - lastSync.getTime()) / (1000 * 60 * 60)
    return hoursSinceLastSync > 24
  }) || []

  if (isLoading) {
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
      {/* Multi-Machine Sync Status */}
      {syncStatus && (
        <Card>
          <CardContent className="pt-6">
            <div className="flex items-center justify-between mb-4">
              <div className="flex items-center gap-4">
                <div className="flex items-center gap-2">
                  <GitBranch className="h-5 w-5" />
                  <h3 className="text-lg font-semibold">Multi-Machine Sync</h3>
                </div>
                {syncStatus.is_syncing && (
                  <Badge variant="secondary" className="animate-pulse">
                    <RefreshCw className="h-3 w-3 mr-1 animate-spin" />
                    Syncing
                  </Badge>
                )}
              </div>
              <Button 
                onClick={() => syncAllMutation.mutate()}
                disabled={syncAllMutation.isPending || syncStatus.is_syncing}
              >
                {syncAllMutation.isPending ? (
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                ) : (
                  <RefreshCw className="h-4 w-4 mr-2" />
                )}
                Sync All
              </Button>
            </div>

            {syncStatus.is_syncing && (
              <div className="space-y-2">
                <div className="flex justify-between text-sm">
                  <span>Progress: {syncStatus.completed_machines}/{syncStatus.total_machines} machines</span>
                  <span>{Math.round((syncStatus.completed_machines / syncStatus.total_machines) * 100)}%</span>
                </div>
                <Progress value={(syncStatus.completed_machines / syncStatus.total_machines) * 100} />
              </div>
            )}

            {outOfSyncMachines.length > 0 && (
              <div className="mt-4 p-3 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-lg">
                <div className="flex items-center gap-2 text-amber-800 dark:text-amber-200">
                  <AlertTriangle className="h-4 w-4" />
                  <span className="font-medium">
                    {outOfSyncMachines.length} machine{outOfSyncMachines.length > 1 ? 's' : ''} out of sync
                  </span>
                </div>
              </div>
            )}
          </CardContent>
        </Card>
      )}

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
          
          <Select value={statusFilter} onValueChange={(value: any) => setStatusFilter(value)}>
            <SelectTrigger className="w-40">
              <Filter className="h-4 w-4 mr-2" />
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">All Machines</SelectItem>
              <SelectItem value="active">Active Only</SelectItem>
              <SelectItem value="inactive">Inactive</SelectItem>
              <SelectItem value="syncing">Syncing</SelectItem>
            </SelectContent>
          </Select>

          <Select value={sortBy} onValueChange={(value: any) => setSortBy(value)}>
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
          {selectedMachines.size >= 2 && (
            <Button variant="outline" onClick={handleCompareClick}>
              Compare ({selectedMachines.size})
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
                <p className="text-sm font-medium text-muted-foreground">Active</p>
                <p className="text-2xl font-bold text-green-600">{activeMachines.length}</p>
              </div>
              <CheckCircle className="h-8 w-8 text-green-600" />
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardContent className="pt-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-muted-foreground">Out of Sync</p>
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
                <p className="text-sm font-medium text-muted-foreground">Syncing</p>
                <p className="text-2xl font-bold text-blue-600">
                  {machines?.filter(m => m.sync_status === 'syncing').length || 0}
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
              onSync={() => syncMachineMutation.mutate(machine.id)}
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
              <p className="text-sm text-muted-foreground">Set up UDS on another device</p>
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
              Machine details and sync information
            </SheetDescription>
          </SheetHeader>
          
          {selectedMachine && (
            <MachineDetailPanel
              machine={selectedMachine}
              onSync={() => syncMachineMutation.mutate(selectedMachine.id)}
              onRemove={() => removeMachineMutation.mutate(selectedMachine.id)}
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
              Compare packages, configurations, and settings across selected machines
            </DialogDescription>
          </DialogHeader>
          
          <MachineComparison
            machineIds={Array.from(selectedMachines)}
            machines={machines || []}
          />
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