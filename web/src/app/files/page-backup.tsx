'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { FileTree } from '@/components/files/file-tree'
import { FileViewer } from '@/components/files/file-viewer'
import { BulkOperations } from '@/components/files/bulk-operations'
import { Button } from '@/components/ui/button'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { useSnapshots } from '@/hooks/use-api'
import { motion, AnimatePresence } from 'framer-motion'
import { useState } from 'react'
import { FileTreeNode } from '@/types'
import { 
  FolderOpen, 
  FileText, 
  CheckSquare, 
  Square,
  X
} from 'lucide-react'

export default function FilesPage() {
  const { data: snapshots } = useSnapshots()
  const [selectedSnapshot, setSelectedSnapshot] = useState<string>('')
  const [selectedFile, setSelectedFile] = useState<{ path: string; node: FileTreeNode } | null>(null)
  const [multiSelect, setMultiSelect] = useState(false)
  const [selectedFiles, setSelectedFiles] = useState<string[]>([])
  const [showBulkOps, setShowBulkOps] = useState(false)

  const handleSnapshotChange = (snapshotId: string) => {
    setSelectedSnapshot(snapshotId)
    setSelectedFile(null)
    setSelectedFiles([])
    setMultiSelect(false)
    setShowBulkOps(false)
  }

  const handleFileSelect = (filePath: string, node: FileTreeNode) => {
    setSelectedFile({ path: filePath, node })
  }

  const handleFileToggle = (filePath: string) => {
    setSelectedFiles(prev => {
      if (prev.includes(filePath)) {
        return prev.filter(f => f !== filePath)
      } else {
        return [...prev, filePath]
      }
    })
  }

  const handleToggleMultiSelect = () => {
    setMultiSelect(!multiSelect)
    if (multiSelect) {
      setSelectedFiles([])
      setShowBulkOps(false)
    }
    setSelectedFile(null)
  }

  const handleShowBulkOps = () => {
    setShowBulkOps(true)
  }

  const handleClearSelection = () => {
    setSelectedFiles([])
    setShowBulkOps(false)
  }

  const handleCloseBulkOps = () => {
    setShowBulkOps(false)
  }

  const handleCloseFileViewer = () => {
    setSelectedFile(null)
  }

  return (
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
          className="flex items-center justify-between"
        >
          <div>
            <h1 className="text-3xl font-bold tracking-tight">File Browser</h1>
            <p className="text-muted-foreground">
              Browse and edit files from your snapshots
            </p>
          </div>
          <div className="flex items-center gap-4">
            {/* Multi-select Toggle */}
            <Button
              variant={multiSelect ? "default" : "outline"}
              onClick={handleToggleMultiSelect}
              className="gap-2"
            >
              {multiSelect ? <CheckSquare className="h-4 w-4" /> : <Square className="h-4 w-4" />}
              Multi-select
            </Button>

            {/* Bulk Operations Button */}
            {multiSelect && selectedFiles.length > 0 && (
              <Button onClick={handleShowBulkOps} className="gap-2">
                <FileText className="h-4 w-4" />
                Bulk Actions ({selectedFiles.length})
              </Button>
            )}

            {/* Snapshot Selector */}
            <Select value={selectedSnapshot} onValueChange={handleSnapshotChange}>
              <SelectTrigger className="w-64">
                <SelectValue placeholder="Select a snapshot" />
              </SelectTrigger>
              <SelectContent>
                {snapshots?.map((snapshot) => (
                  <SelectItem key={snapshot.id} value={snapshot.id}>
                    {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
        </motion.div>

        {/* Main Content */}
        {selectedSnapshot ? (
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5, delay: 0.1 }}
            className="grid grid-cols-1 lg:grid-cols-12 gap-6 h-[calc(100vh-12rem)]"
          >
            {/* File Tree - Left Pane */}
            <div className={`${selectedFile ? 'lg:col-span-4' : 'lg:col-span-12'} transition-all duration-300`}>
              <motion.div
                layout
                className="h-full border rounded-lg bg-card"
              >
                <div className="flex items-center gap-2 p-3 border-b">
                  <FolderOpen className="h-5 w-5" />
                  <h2 className="font-semibold">File Explorer</h2>
                  {multiSelect && selectedFiles.length > 0 && (
                    <div className="flex items-center gap-2 ml-auto">
                      <span className="text-sm text-muted-foreground">
                        {selectedFiles.length} selected
                      </span>
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={handleClearSelection}
                      >
                        <X className="h-3 w-3" />
                      </Button>
                    </div>
                  )}
                </div>
                <FileTree
                  snapshotId={selectedSnapshot}
                  selectedFile={selectedFile?.path}
                  onFileSelect={handleFileSelect}
                  selectedFiles={selectedFiles}
                  onFileToggle={handleFileToggle}
                  multiSelect={multiSelect}
                />
              </motion.div>
            </div>

            {/* File Viewer - Right Pane */}
            <AnimatePresence mode="wait">
              {selectedFile && (
                <motion.div
                  key={selectedFile.path}
                  initial={{ opacity: 0, x: 20 }}
                  animate={{ opacity: 1, x: 0 }}
                  exit={{ opacity: 0, x: 20 }}
                  transition={{ duration: 0.3 }}
                  className="lg:col-span-8"
                >
                  <div className="h-full border rounded-lg bg-card overflow-hidden">
                    <FileViewer
                      snapshotId={selectedSnapshot}
                      filePath={selectedFile.path}
                      fileNode={selectedFile.node}
                      onClose={handleCloseFileViewer}
                    />
                  </div>
                </motion.div>
              )}
            </AnimatePresence>
          </motion.div>
        ) : (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            className="flex items-center justify-center h-64 border-2 border-dashed border-muted-foreground/25 rounded-lg"
          >
            <div className="text-center text-muted-foreground">
              <FolderOpen className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p className="text-lg font-medium">Select a snapshot to browse files</p>
              <p className="text-sm">Choose a snapshot from the dropdown above to start exploring files</p>
            </div>
          </motion.div>
        )}

        {/* Bulk Operations Panel */}
        <AnimatePresence>
          {showBulkOps && selectedFiles.length > 0 && (
            <BulkOperations
              snapshotId={selectedSnapshot}
              selectedFiles={selectedFiles}
              onClearSelection={handleClearSelection}
              onClose={handleCloseBulkOps}
            />
          )}
        </AnimatePresence>
      </motion.div>
    </DashboardLayout>
  )
}