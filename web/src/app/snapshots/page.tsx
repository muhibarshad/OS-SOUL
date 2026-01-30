'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { CreateSnapshotDialog } from '@/components/snapshots/create-snapshot-dialog'
import { SnapshotsFilterBar } from '@/components/snapshots/snapshots-filter-bar'
import { SnapshotsTimeline } from '@/components/snapshots/snapshots-timeline'
import { SnapshotDetailPanel } from '@/components/snapshots/snapshot-detail-panel'
import { SnapshotComparison } from '@/components/snapshots/snapshot-comparison'
import { ConnectionStatus } from '@/components/shared/connection-status'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { motion, AnimatePresence } from 'framer-motion'
import { useState, useEffect } from 'react'
import { Snapshot } from '@/types'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import { useQueryClient } from '@tanstack/react-query'
import { GitCompare, X, Camera, Sparkles } from 'lucide-react'
import { toast } from 'sonner'

export default function SnapshotsPage() {
  const [filters, setFilters] = useState<{
    machine?: string
    tags?: string[]
    dateFrom?: string
    dateTo?: string
  }>({})
  
  const [selectedSnapshot, setSelectedSnapshot] = useState<Snapshot | null>(null)
  const [compareMode, setCompareMode] = useState(false)
  const [selectedForComparison, setSelectedForComparison] = useState<string[]>([])
  const [showComparison, setShowComparison] = useState(false)
  const [newSnapshotBanner, setNewSnapshotBanner] = useState<string | null>(null)

  const { lastMessage } = useWebSocketContext()
  const queryClient = useQueryClient()

  // Handle real-time WebSocket events
  useEffect(() => {
    if (!lastMessage) return

    switch (lastMessage.type) {
      case 'snapshot_started':
        toast.info('Creating snapshot...', {
          description: lastMessage.data.description || 'Capturing system state'
        })
        break
      case 'snapshot_progress':
        const progress = lastMessage.data.progress || 0
        toast.loading(`Snapshot progress: ${progress}%`, {
          id: 'snapshot-progress',
          duration: Infinity
        })
        break
      case 'snapshot_created':
        toast.dismiss('snapshot-progress')
        toast.success('New snapshot created!', {
          description: `${lastMessage.data.description || 'Untitled'} is now available`,
          duration: 5000
        })
        
        // Show banner for new snapshot
        setNewSnapshotBanner(lastMessage.data.id)
        setTimeout(() => setNewSnapshotBanner(null), 10000)
        
        // Invalidate queries to refresh the list
        queryClient.invalidateQueries({ queryKey: ['snapshots'] })
        queryClient.invalidateQueries({ queryKey: ['status'] })
        break
      case 'error':
        toast.error('Snapshot operation failed', {
          description: lastMessage.data.message || 'Please try again'
        })
        break
    }
  }, [lastMessage, queryClient])

  const handleSelectSnapshot = (snapshot: Snapshot) => {
    setSelectedSnapshot(snapshot)
    setShowComparison(false)
  }

  const handleToggleCompareMode = () => {
    setCompareMode(!compareMode)
    if (!compareMode) {
      setSelectedForComparison([])
      setShowComparison(false)
      setSelectedSnapshot(null)
    }
  }

  const handleToggleComparison = (snapshotId: string) => {
    if (selectedForComparison.includes(snapshotId)) {
      setSelectedForComparison(prev => prev.filter(id => id !== snapshotId))
    } else if (selectedForComparison.length < 2) {
      setSelectedForComparison(prev => [...prev, snapshotId])
    }
  }

  const handleClearComparison = () => {
    setSelectedForComparison([])
    setShowComparison(false)
  }

  const handleStartComparison = () => {
    if (selectedForComparison.length === 2) {
      setShowComparison(true)
      setSelectedSnapshot(null)
    }
  }

  const handleCloseDetailPanel = () => {
    setSelectedSnapshot(null)
  }

  const handleCloseComparison = () => {
    setShowComparison(false)
  }

  return (
    <DashboardLayout>
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ duration: 0.5 }}
        className="space-y-6"
      >
        {/* New Snapshot Banner */}
        <AnimatePresence>
          {newSnapshotBanner && (
            <motion.div
              initial={{ opacity: 0, y: -20 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -20 }}
              className="bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-lg p-4"
            >
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-3">
                  <div className="flex items-center justify-center w-8 h-8 bg-green-100 dark:bg-green-800 rounded-full">
                    <Sparkles className="h-4 w-4 text-green-600 dark:text-green-400" />
                  </div>
                  <div>
                    <p className="font-medium text-green-800 dark:text-green-200">
                      New Snapshot Available
                    </p>
                    <p className="text-sm text-green-600 dark:text-green-400">
                      A new snapshot has just been created and is ready to view
                    </p>
                  </div>
                </div>
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => {
                    // Find and select the new snapshot
                    queryClient.invalidateQueries({ queryKey: ['snapshots'] }).then(() => {
                      // This would ideally select the specific snapshot
                      setNewSnapshotBanner(null)
                    })
                  }}
                >
                  View Now
                </Button>
              </div>
            </motion.div>
          )}
        </AnimatePresence>

        {/* Header */}
        <motion.div
          initial={{ opacity: 0, y: -20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5 }}
          className="flex items-center justify-between"
        >
          <div>
            <h1 className="text-3xl font-bold tracking-tight">Snapshots</h1>
            <p className="text-muted-foreground">
              Manage and compare system snapshots with real-time updates
            </p>
          </div>
          <div className="flex items-center gap-3">
            <ConnectionStatus />
            <CreateSnapshotDialog />
          </div>
        </motion.div>

        {/* Filter Bar */}
        <SnapshotsFilterBar
          filters={filters}
          onFiltersChange={setFilters}
          compareMode={compareMode}
          onToggleCompareMode={handleToggleCompareMode}
          selectedForComparison={selectedForComparison}
          onClearComparison={handleClearComparison}
        />

        {/* Main Content */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          {/* Timeline - Left Side */}
          <div className={`${selectedSnapshot || showComparison ? 'lg:col-span-2' : 'lg:col-span-3'}`}>
            <SnapshotsTimeline
              filters={filters}
              selectedSnapshot={selectedSnapshot?.id}
              onSelectSnapshot={handleSelectSnapshot}
              compareMode={compareMode}
              selectedForComparison={selectedForComparison}
              onToggleComparison={handleToggleComparison}
            />
          </div>

          {/* Detail Panel - Right Side */}
          <AnimatePresence mode="wait">
            {selectedSnapshot && !showComparison && (
              <motion.div
                key="detail-panel"
                initial={{ opacity: 0, x: 20 }}
                animate={{ opacity: 1, x: 0 }}
                exit={{ opacity: 0, x: 20 }}
                transition={{ duration: 0.3 }}
                className="lg:col-span-1"
              >
                <div className="sticky top-6">
                  <SnapshotDetailPanel
                    snapshotId={selectedSnapshot.id}
                    onClose={handleCloseDetailPanel}
                  />
                </div>
              </motion.div>
            )}

            {showComparison && selectedForComparison.length === 2 && (
              <motion.div
                key="comparison-panel"
                initial={{ opacity: 0, x: 20 }}
                animate={{ opacity: 1, x: 0 }}
                exit={{ opacity: 0, x: 20 }}
                transition={{ duration: 0.3 }}
                className="lg:col-span-1"
              >
                <div className="sticky top-6">
                  <SnapshotComparison
                    snapshotA={selectedForComparison[0]}
                    snapshotB={selectedForComparison[1]}
                    onClose={handleCloseComparison}
                  />
                </div>
              </motion.div>
            )}
          </AnimatePresence>
        </div>

        {/* Compare Mode Instructions */}
        <AnimatePresence>
          {compareMode && (
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -20 }}
              className="fixed bottom-6 right-6 bg-primary text-primary-foreground p-4 rounded-lg shadow-lg max-w-sm"
            >
              <div className="flex items-start justify-between gap-2">
                <div>
                  <h4 className="font-medium">Compare Mode Active</h4>
                  <p className="text-sm opacity-90">
                    Select up to 2 snapshots to compare their differences.
                  </p>
                  <p className="text-xs opacity-75 mt-1">
                    Selected: {selectedForComparison.length}/2
                  </p>
                </div>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={handleToggleCompareMode}
                  className="text-primary-foreground hover:bg-primary-foreground/20"
                >
                  <X className="h-4 w-4" />
                </Button>
              </div>
            </motion.div>
          )}
        </AnimatePresence>
      </motion.div>
    </DashboardLayout>
  )
}