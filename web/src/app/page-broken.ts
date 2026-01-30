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
    <DashboardLayout>
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ duration: 0.5 }}
        className="space-y-6"
      >
        {/* Header */}
        <motion.div
          initial={{ opacity: 0, y: -20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5 }}
        >
          <h1 className="text-3xl font-bold tracking-tight">Dashboard</h1>
          <p className="text-muted-foreground">
            Monitor your development environment and manage snapshots
          </p>
        </motion.div>

        {/* Main Grid - 3 Column Responsive Layout */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          {/* System Status Card - Left Column */}
          <div className="lg:col-span-1">
            <SystemStatusCard />
          </div>

          {/* Recent Activity Timeline - Middle Column */}
          <div className="lg:col-span-1">
            <ActivityTimeline />
          </div>

          {/* Quick Actions - Right Column */}
          <div className="lg:col-span-1">
            <QuickActionsCard />
          </div>
        </div>

        {/* Additional Dashboard Widgets */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, delay: 0.3 }}
          className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4"
        >
          {/* Quick Metrics Cards */}
          <motion.div
            whileHover={{ scale: 1.02 }}
            transition={{ type: "spring", stiffness: 300 }}
            className="p-4 bg-gradient-to-br from-blue-50 to-blue-100 dark:from-blue-950 dark:to-blue-900 rounded-lg border"
          >
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-muted-foreground">Storage Used</p>
                <p className="text-2xl font-bold">2.4 GB</p>
              </div>
              <div className="w-12 h-12 bg-blue-500 rounded-lg flex items-center justify-center">
                <motion.div
                  animate={{ rotate: 360 }}
                  transition={{ duration: 20, repeat: Infinity, ease: "linear" }}
                >
                  📊
                </motion.div>
              </div>
            </div>
          </motion.div>

          <motion.div
            whileHover={{ scale: 1.02 }}
            transition={{ type: "spring", stiffness: 300 }}
            className="p-4 bg-gradient-to-br from-green-50 to-green-100 dark:from-green-950 dark:to-green-900 rounded-lg border"
          >
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-muted-foreground">Sync Health</p>
                <p className="text-2xl font-bold">98%</p>
              </div>
              <div className="w-12 h-12 bg-green-500 rounded-lg flex items-center justify-center">
                <motion.div
                  animate={{ scale: [1, 1.1, 1] }}
                  transition={{ duration: 2, repeat: Infinity }}
                >
                  ✅
                </motion.div>
              </div>
            </div>
          </motion.div>

          <motion.div
            whileHover={{ scale: 1.02 }}
            transition={{ type: "spring", stiffness: 300 }}
            className="p-4 bg-gradient-to-br from-purple-50 to-purple-100 dark:from-purple-950 dark:to-purple-900 rounded-lg border"
          >
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-muted-foreground">Active Machines</p>
                <p className="text-2xl font-bold">1</p>
              </div>
              <div className="w-12 h-12 bg-purple-500 rounded-lg flex items-center justify-center">
                <motion.div
                  animate={{ y: [0, -2, 0] }}
                  transition={{ duration: 1.5, repeat: Infinity }}
                >
                  💻
                </motion.div>
              </div>
            </div>
          </motion.div>

          <motion.div
            whileHover={{ scale: 1.02 }}
            transition={{ type: "spring", stiffness: 300 }}
            className="p-4 bg-gradient-to-br from-orange-50 to-orange-100 dark:from-orange-950 dark:to-orange-900 rounded-lg border"
          >
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-muted-foreground">Uptime</p>
                <p className="text-2xl font-bold">24h</p>
              </div>
              <div className="w-12 h-12 bg-orange-500 rounded-lg flex items-center justify-center">
                <motion.div
                  animate={{ rotate: [0, 10, -10, 0] }}
                  transition={{ duration: 3, repeat: Infinity }}
                >
                  ⏱️
                </motion.div>
              </div>
            </div>
          </motion.div>
        </motion.div>
      </motion.div>
    </DashboardLayout>
  )
}