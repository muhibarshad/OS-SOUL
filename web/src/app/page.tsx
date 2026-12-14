'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { SystemStatusCard } from '@/components/dashboard/system-status-card'
import { ActivityTimeline } from '@/components/dashboard/activity-timeline'
import { QuickActionsCard } from '@/components/dashboard/quick-actions-card'
import { ActivityChart } from '@/components/dashboard/activity-chart'
import { LiveFeedCard } from '@/components/dashboard/live-feed-card'
import { ConnectionStatus } from '@/components/shared/connection-status'
import { motion } from 'framer-motion'

export default function DashboardPage() {
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-3xl font-bold tracking-tight">Dashboard</h1>
            <p className="text-muted-foreground">Your environment&apos;s snapshots, sync state and live changes</p>
          </div>
          <ConnectionStatus />
        </div>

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

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, delay: 0.15 }}
        >
          <ActivityChart />
        </motion.div>

        <div className="grid gap-6 lg:grid-cols-3">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5, delay: 0.2 }}
            className="lg:col-span-2"
          >
            <ActivityTimeline />
          </motion.div>
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5, delay: 0.25 }}
          >
            <LiveFeedCard />
          </motion.div>
        </div>
      </div>
    </DashboardLayout>
  )
}
