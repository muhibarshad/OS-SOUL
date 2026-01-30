'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { SystemStatusCard } from '@/components/dashboard/system-status-card'
import { ActivityTimeline } from '@/components/dashboard/activity-timeline'
import { QuickActionsCard } from '@/components/dashboard/quick-actions-card'
import { ConnectionStatus } from '@/components/shared/connection-status'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import { useQueryClient } from '@tanstack/react-query'
import { motion } from 'framer-motion'
import { useEffect } from 'react'
import { toast } from 'sonner'

export default function DashboardPage() {
  const { messages, lastMessage } = useWebSocketContext()
  const queryClient = useQueryClient()

  // Handle real-time WebSocket events
  useEffect(() => {
    if (!lastMessage) return

    // Show toast notifications for events
    switch (lastMessage.type) {
      case 'snapshot_started':
        toast.info('Snapshot capture started', {
          description: 'Creating system snapshot...'
        })
        queryClient.invalidateQueries({ queryKey: ['status'] })
        break
      case 'snapshot_progress':
        const snapProgress = lastMessage.data.progress || 0
        toast.loading(`Snapshot progress: ${snapProgress}%`, {
          id: 'snapshot-progress',
          duration: Infinity
        })
        break
      case 'snapshot_created':
        toast.dismiss('snapshot-progress')
        toast.success('Snapshot completed successfully', {
          description: `Snapshot "${lastMessage.data.description || 'Untitled'}" is ready`,
          action: {
            label: 'View',
            onClick: () => window.location.href = '/snapshots'
          }
        })
        // Invalidate queries to refresh data
        queryClient.invalidateQueries({ queryKey: ['snapshots'] })
        queryClient.invalidateQueries({ queryKey: ['status'] })
        queryClient.invalidateQueries({ queryKey: ['activity'] })
        break
      case 'sync_started':
        toast.info('Sync operation started', {
          description: 'Synchronizing configuration files...'
        })
        queryClient.invalidateQueries({ queryKey: ['status'] })
        break
      case 'sync_progress':
        const syncProgress = lastMessage.data.progress || 0
        toast.loading(`Sync progress: ${syncProgress}%`, {
          id: 'sync-progress',
          duration: Infinity
        })
        break
      case 'sync_completed':
        toast.dismiss('sync-progress')
        toast.success('Sync completed successfully', {
          description: `Synced ${lastMessage.data.files_synced || 0} files`
        })
        queryClient.invalidateQueries({ queryKey: ['status'] })
        queryClient.invalidateQueries({ queryKey: ['activity'] })
        break
      case 'restore_started':
        toast.info('Restore operation started', {
          description: `Restoring from snapshot "${lastMessage.data.snapshot_id}"`
        })
        queryClient.invalidateQueries({ queryKey: ['status'] })
        break
      case 'restore_progress':
        const restoreProgress = lastMessage.data.progress || 0
        toast.loading(`Restore progress: ${restoreProgress}%`, {
          id: 'restore-progress',
          duration: Infinity
        })
        break
      case 'restore_completed':
        toast.dismiss('restore-progress')
        toast.success('Restore completed successfully', {
          description: 'System has been restored'
        })
        queryClient.invalidateQueries({ queryKey: ['status'] })
        queryClient.invalidateQueries({ queryKey: ['activity'] })
        break
      case 'file_changed':
        toast.info('File changed', {
          description: `${lastMessage.data.path}`,
          duration: 2000
        })
        // Refresh file count in status if we're tracking that
        queryClient.invalidateQueries({ queryKey: ['status'] })
        break
      case 'package_installed':
        toast.success('Package installed', {
          description: `${lastMessage.data.name} ${lastMessage.data.version || ''}`
        })
        queryClient.invalidateQueries({ queryKey: ['packages'] })
        break
      case 'error':
        toast.error('System error', {
          description: lastMessage.data.message || 'An unknown error occurred'
        })
        break
    }
  }, [lastMessage, queryClient])

  return (
    <DashboardLayout>
      <div className="space-y-6">
        {/* Header with connection status */}
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-3xl font-bold tracking-tight">Dashboard</h1>
            <p className="text-muted-foreground">
              Real-time monitoring and control of your UDS system
            </p>
          </div>
          <ConnectionStatus />
        </div>

        {/* Main dashboard content */}
        <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5 }}
            className="lg:col-span-2"
          >
            <SystemStatusCard />
          </motion.div>
          
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5, delay: 0.1 }}
          >
            <QuickActionsCard />
          </motion.div>
        </div>

        {/* Activity timeline */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, delay: 0.2 }}
        >
          <ActivityTimeline />
        </motion.div>

        {/* Real-time message indicator */}
        {messages.length > 0 && (
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            className="fixed bottom-4 right-4 bg-background border rounded-lg p-2 shadow-lg max-w-xs"
          >
            <p className="text-xs text-muted-foreground">
              Live updates active • {messages.length} events received
            </p>
          </motion.div>
        )}
      </div>
    </DashboardLayout>
  )
}
