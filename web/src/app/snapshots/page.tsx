'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { CreateSnapshotDialog } from '@/components/snapshots/create-snapshot-dialog'
import { SnapshotsFilterBar } from '@/components/snapshots/snapshots-filter-bar'
import { SnapshotsTimeline } from '@/components/snapshots/snapshots-timeline'
import { SnapshotDetailPanel } from '@/components/snapshots/snapshot-detail-panel'
import { SnapshotComparison } from '@/components/snapshots/snapshot-comparison'
import { ConnectionStatus } from '@/components/shared/connection-status'
import { Button } from '@/components/ui/button'
import { motion, AnimatePresence } from 'framer-motion'
import { useState, useEffect } from 'react'
import { Snapshot } from '@/types'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import { useSnapshots, type SnapshotFilters } from '@/hooks/use-api'
import { X, Sparkles } from 'lucide-react'

export default function SnapshotsPage() {
  const [filters, setFilters] = useState<SnapshotFilters>({})
  
  const [selectedSnapshot, setSelectedSnapshot] = useState<Snapshot | null>(null)
  const [compareMode, setCompareMode] = useState(false)
  const [selectedForComparison, setSelectedForComparison] = useState<string[]>([])
  const [showComparison, setShowComparison] = useState(false)
  const [newSnapshotBanner, setNewSnapshotBanner] = useState<Snapshot | null>(null)

  const { lastMessage } = useWebSocketContext()
  const { data: snapshots } = useSnapshots(filters)

  // The diff endpoint expects a = older (base), b = newer.
  const [compareBase, compareTarget] = [...selectedForComparison].sort((x, y) => {
    const tx = snapshots?.find((s) => s.id === x)?.timestamp ?? ''
    const ty = snapshots?.find((s) => s.id === y)?.timestamp ?? ''
    return tx.localeCompare(ty)
  })

  // Toasts and query invalidation for WS events live in the websocket hook;
  // here we only surface a banner for a freshly completed snapshot.
  useEffect(() => {
    if (lastMessage?.type !== 'snapshot_completed') return
    const snapshot = lastMessage.data.snapshot
    setNewSnapshotBanner(snapshot)
    const timer = setTimeout(() => setNewSnapshotBanner(null), 10000)
    return () => clearTimeout(timer)
  }, [lastMessage])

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
                      {newSnapshotBanner.message || 'Untitled snapshot'} on {newSnapshotBanner.machine_name} is ready to view
                    </p>
                  </div>
                </div>
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => {
                    setCompareMode(false)
                    setShowComparison(false)
                    setSelectedSnapshot(newSnapshotBanner)
                    setNewSnapshotBanner(null)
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
          onStartComparison={handleStartComparison}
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
                    snapshotA={compareBase}
                    snapshotB={compareTarget}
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
                    Select 2 snapshots, then press Compare selected.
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