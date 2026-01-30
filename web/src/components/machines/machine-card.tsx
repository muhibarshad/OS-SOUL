'use client'

import { Card, CardContent, CardHeader } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { motion } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { 
  Monitor, 
  MoreVertical, 
  RefreshCw, 
  Trash2, 
  Copy,
  Wifi,
  WifiOff,
  Clock,
  HardDrive,
  Cpu,
  AlertTriangle,
  CheckCircle,
  Loader2
} from 'lucide-react'
import type { Machine } from '@/types'

interface MachineCardProps {
  machine: Machine
  isCurrentMachine: boolean
  isSelected: boolean
  onSelect: (selected: boolean) => void
  onClick: () => void
  onSync: () => void
}

export function MachineCard({ 
  machine, 
  isCurrentMachine, 
  isSelected, 
  onSelect, 
  onClick,
  onSync 
}: MachineCardProps) {
  const now = new Date()
  const lastSeen = new Date(machine.last_seen)
  const minutesSinceLastSeen = (now.getTime() - lastSeen.getTime()) / (1000 * 60)
  const isActive = minutesSinceLastSeen < 5

  const lastSync = machine.last_sync ? new Date(machine.last_sync) : null
  const hoursSinceLastSync = lastSync ? (now.getTime() - lastSync.getTime()) / (1000 * 60 * 60) : null
  const isOutOfSync = !lastSync || (hoursSinceLastSync && hoursSinceLastSync > 24)

  const getStatusColor = () => {
    if (machine.sync_status === 'syncing') return 'bg-blue-100 text-blue-800 dark:bg-blue-900 dark:text-blue-300'
    if (!isActive) return 'bg-gray-100 text-gray-800 dark:bg-gray-900 dark:text-gray-300'
    if (isOutOfSync) return 'bg-amber-100 text-amber-800 dark:bg-amber-900 dark:text-amber-300'
    return 'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-300'
  }

  const getStatusIcon = () => {
    if (machine.sync_status === 'syncing') return <Loader2 className="h-3 w-3 animate-spin" />
    if (!isActive) return <WifiOff className="h-3 w-3" />
    if (isOutOfSync) return <AlertTriangle className="h-3 w-3" />
    return <CheckCircle className="h-3 w-3" />
  }

  const getStatusText = () => {
    if (machine.sync_status === 'syncing') return 'Syncing'
    if (!isActive) return 'Offline'
    if (isOutOfSync) return 'Out of Sync'
    return 'Active'
  }

  const handleCardClick = (e: React.MouseEvent) => {
    // Don't trigger card click if clicking on checkbox or dropdown
    if ((e.target as HTMLElement).closest('[data-no-card-click]')) {
      return
    }
    onClick()
  }

  const handleCheckboxChange = (checked: boolean) => {
    onSelect(checked)
  }

  const copyMachineId = () => {
    navigator.clipboard.writeText(machine.id)
  }

  return (
    <motion.div
      initial={{ opacity: 0, scale: 0.9 }}
      animate={{ opacity: 1, scale: 1 }}
      exit={{ opacity: 0, scale: 0.9 }}
      transition={{ duration: 0.3 }}
      whileHover={{ scale: 1.02 }}
      whileTap={{ scale: 0.98 }}
    >
      <Card 
        className={`cursor-pointer transition-all duration-200 hover:shadow-md ${
          isCurrentMachine ? 'ring-2 ring-primary' : ''
        } ${isSelected ? 'ring-2 ring-blue-500' : ''}`}
        onClick={handleCardClick}
      >
        <CardHeader className="pb-3">
          <div className="flex items-start justify-between">
            <div className="flex items-center gap-2">
              <Checkbox
                checked={isSelected}
                onCheckedChange={handleCheckboxChange}
                data-no-card-click
                className="mt-1"
              />
              <div className="flex-1">
                <div className="flex items-center gap-2">
                  <Monitor className="h-4 w-4 text-muted-foreground" />
                  <h3 className="font-semibold text-lg truncate">{machine.hostname}</h3>
                </div>
                {isCurrentMachine && (
                  <Badge variant="secondary" className="mt-1">
                    This Machine
                  </Badge>
                )}
              </div>
            </div>
            
            <DropdownMenu>
              <DropdownMenuTrigger asChild data-no-card-click>
                <Button variant="ghost" size="sm">
                  <MoreVertical className="h-4 w-4" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem onClick={onSync}>
                  <RefreshCw className="h-4 w-4 mr-2" />
                  Sync Now
                </DropdownMenuItem>
                <DropdownMenuItem onClick={copyMachineId}>
                  <Copy className="h-4 w-4 mr-2" />
                  Copy Machine ID
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem className="text-destructive">
                  <Trash2 className="h-4 w-4 mr-2" />
                  Remove Machine
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        </CardHeader>

        <CardContent className="space-y-3">
          {/* Status Badge */}
          <div className="flex items-center justify-between">
            <Badge className={getStatusColor()}>
              {getStatusIcon()}
              <span className="ml-1">{getStatusText()}</span>
            </Badge>
            {isActive && (
              <div className="flex items-center gap-1 text-xs text-muted-foreground">
                <Wifi className="h-3 w-3" />
                Online
              </div>
            )}
          </div>

          {/* System Info */}
          <div className="space-y-2 text-sm">
            <div className="flex items-center justify-between">
              <span className="text-muted-foreground">OS:</span>
              <span className="font-medium">{machine.os_version || 'Unknown'}</span>
            </div>
            <div className="flex items-center justify-between">
              <span className="text-muted-foreground">Kernel:</span>
              <span className="font-medium">{machine.kernel_version || 'Unknown'}</span>
            </div>
            <div className="flex items-center justify-between">
              <span className="text-muted-foreground">Arch:</span>
              <span className="font-medium">{machine.arch}</span>
            </div>
            {machine.ip_address && (
              <div className="flex items-center justify-between">
                <span className="text-muted-foreground">IP:</span>
                <span className="font-mono text-xs">{machine.ip_address}</span>
              </div>
            )}
          </div>

          {/* Machine ID */}
          <div className="pt-2 border-t">
            <div className="flex items-center justify-between text-xs">
              <span className="text-muted-foreground">Machine ID:</span>
              <span className="font-mono text-muted-foreground">
                {machine.id.substring(0, 8)}...
              </span>
            </div>
          </div>

          {/* Sync Info */}
          <div className="space-y-1 text-xs text-muted-foreground">
            <div className="flex items-center gap-1">
              <Clock className="h-3 w-3" />
              <span>
                Last seen: {formatDistanceToNow(lastSeen, { addSuffix: true })}
              </span>
            </div>
            {lastSync && (
              <div className="flex items-center gap-1">
                <RefreshCw className="h-3 w-3" />
                <span>
                  Last sync: {formatDistanceToNow(lastSync, { addSuffix: true })}
                </span>
              </div>
            )}
          </div>

          {/* Quick Stats */}
          <div className="flex items-center justify-between pt-2 border-t text-xs">
            <div className="flex items-center gap-1">
              <HardDrive className="h-3 w-3" />
              <span>{machine.snapshot_count} snapshots</span>
            </div>
            {machine.package_count && (
              <div className="flex items-center gap-1">
                <Cpu className="h-3 w-3" />
                <span>{machine.package_count} packages</span>
              </div>
            )}
          </div>
        </CardContent>
      </Card>
    </motion.div>
  )
}