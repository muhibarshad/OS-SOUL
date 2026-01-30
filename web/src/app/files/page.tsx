'use client'

import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { FileTree } from '@/components/files/file-tree'
import { FileViewer } from '@/components/files/file-viewer'
import { BulkOperations } from '@/components/files/bulk-operations'
import { ConnectionStatus } from '@/components/shared/connection-status'
import { Button } from '@/components/ui/button'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Badge } from '@/components/ui/badge'
import { useSnapshots } from '@/hooks/use-api'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import { useQueryClient } from '@tanstack/react-query'
import { motion, AnimatePresence } from 'framer-motion'
import { useState, useEffect } from 'react'
import { FileTreeNode } from '@/types'
import { 
  FolderOpen, 
  FileText, 
  CheckSquare, 
  Square,
  X,
  File,
  AlertTriangle,
  RefreshCw
} from 'lucide-react'
import { toast } from 'sonner'

export default function FilesPage() {
  const [selectedFile, setSelectedFile] = useState<FileTreeNode | null>(null)
  const [selectedSnapshot, setSelectedSnapshot] = useState<string>('latest')
  const [selectedFiles, setSelectedFiles] = useState<Set<string>>(new Set())
  const [showBulkOps, setShowBulkOps] = useState(false)
  const [unsavedChanges, setUnsavedChanges] = useState(false)
  const [changedFiles, setChangedFiles] = useState<Set<string>>(new Set())

  const { data: snapshots } = useSnapshots()
  const { lastMessage } = useWebSocketContext()
  const queryClient = useQueryClient()

  // Handle real-time WebSocket events
  useEffect(() => {
    if (!lastMessage) return

    switch (lastMessage.type) {
      case 'file_changed':
        const filePath = lastMessage.data.path
        const changeType = lastMessage.data.change_type || 'modified'
        
        // Add to changed files set
        setChangedFiles(prev => new Set(prev).add(filePath))
        
        // Show toast notification
        toast.info('File changed', {
          description: `${filePath} was ${changeType}`,
          duration: 3000,
          action: {
            label: 'View',
            onClick: () => {
              // Navigate to the file if not already viewing it
              if (selectedFile?.path !== filePath) {
                // This would ideally select the file in the tree
                queryClient.invalidateQueries({ queryKey: ['files'] })
              }
            }
          }
        })
        
        // If we're currently viewing this file, refresh content
        if (selectedFile?.path === filePath) {
          toast.loading('Refreshing file content...', {
            id: 'file-refresh',
            duration: 2000
          })
          
          setTimeout(() => {
            queryClient.invalidateQueries({ queryKey: ['files', 'content', filePath] })
            toast.dismiss('file-refresh')
            toast.success('File content updated')
          }, 1000)
        }
        
        // Refresh file tree
        queryClient.invalidateQueries({ queryKey: ['files'] })
        break
        
      case 'sync_completed':
        toast.success('File sync completed', {
          description: 'File tree has been updated'
        })
        queryClient.invalidateQueries({ queryKey: ['files'] })
        break
        
      case 'restore_completed':
        toast.info('Files restored', {
          description: 'File tree has been updated from snapshot'
        })
        queryClient.invalidateQueries({ queryKey: ['files'] })
        break
        
      case 'error':
        if (lastMessage.data.context === 'file_operation') {
          toast.error('File operation failed', {
            description: lastMessage.data.message
          })
        }
        break
    }
  }, [lastMessage, selectedFile, queryClient])

  const handleFileSelect = (file: FileTreeNode) => {
    if (unsavedChanges) {
      const confirm = window.confirm('You have unsaved changes. Are you sure you want to switch files?')
      if (!confirm) return
    }
    
    setSelectedFile(file)
    setUnsavedChanges(false)
    
    // Remove from changed files when viewing
    setChangedFiles(prev => {
      const newSet = new Set(prev)
      newSet.delete(file.path)
      return newSet
    })
  }

  const handleFileChange = () => {
    setUnsavedChanges(true)
  }

  const handleFileSave = () => {
    setUnsavedChanges(false)
    toast.success('File saved successfully')
  }

  const handleBulkSelect = (fileId: string) => {
    setSelectedFiles(prev => {
      const newSet = new Set(prev)
      if (newSet.has(fileId)) {
        newSet.delete(fileId)
      } else {
        newSet.add(fileId)
      }
      return newSet
    })
  }

  const handleClearSelection = () => {
    setSelectedFiles(new Set())
    setShowBulkOps(false)
  }

  return (
    <DashboardLayout>
      <div className="space-y-6">
        {/* Header */}
        <motion.div
          initial={{ opacity: 0, y: -20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5 }}
          className="flex items-center justify-between"
        >
          <div>
            <h1 className="text-3xl font-bold tracking-tight">Files</h1>
            <p className="text-muted-foreground">
              Browse and edit tracked files with real-time updates
            </p>
          </div>
          <div className="flex items-center gap-3">
            {/* Changed files indicator */}
            {changedFiles.size > 0 && (
              <Badge variant="secondary" className="gap-2">
                <AlertTriangle className="h-3 w-3" />
                {changedFiles.size} changed
              </Badge>
            )}
            
            {/* Unsaved changes indicator */}
            {unsavedChanges && (
              <Badge variant="outline" className="gap-2 text-orange-600 border-orange-200">
                <FileText className="h-3 w-3" />
                Unsaved changes
              </Badge>
            )}
            
            <ConnectionStatus />
          </div>
        </motion.div>

        {/* Changed files banner */}
        <AnimatePresence>
          {changedFiles.size > 0 && (
            <motion.div
              initial={{ opacity: 0, y: -20 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -20 }}
              className="bg-orange-50 dark:bg-orange-900/20 border border-orange-200 dark:border-orange-800 rounded-lg p-4"
            >
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-3">
                  <div className="flex items-center justify-center w-8 h-8 bg-orange-100 dark:bg-orange-800 rounded-full">
                    <RefreshCw className="h-4 w-4 text-orange-600 dark:text-orange-400" />
                  </div>
                  <div>
                    <p className="font-medium text-orange-800 dark:text-orange-200">
                      Files Changed
                    </p>
                    <p className="text-sm text-orange-600 dark:text-orange-400">
                      {changedFiles.size} file(s) have been modified
                    </p>
                  </div>
                </div>
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => {
                    queryClient.invalidateQueries({ queryKey: ['files'] })
                    setChangedFiles(new Set())
                  }}
                >
                  Refresh All
                </Button>
              </div>
            </motion.div>
          )}
        </AnimatePresence>

        {/* Controls */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, delay: 0.1 }}
          className="flex items-center justify-between"
        >
          <div className="flex items-center gap-4">
            <Select value={selectedSnapshot} onValueChange={setSelectedSnapshot}>
              <SelectTrigger className="w-48">
                <SelectValue placeholder="Select snapshot" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="latest">Latest</SelectItem>
                {snapshots?.map(snapshot => (
                  <SelectItem key={snapshot.id} value={snapshot.id}>
                    {snapshot.description || snapshot.id}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>

            <Button
              variant="outline"
              size="sm"
              onClick={() => setShowBulkOps(!showBulkOps)}
              className="gap-2"
            >
              {showBulkOps ? <X className="h-4 w-4" /> : <CheckSquare className="h-4 w-4" />}
              {showBulkOps ? 'Cancel Selection' : 'Bulk Select'}
            </Button>

            {selectedFiles.size > 0 && (
              <Button
                variant="secondary"
                size="sm"
                onClick={handleClearSelection}
                className="gap-2"
              >
                Clear Selection ({selectedFiles.size})
              </Button>
            )}
          </div>

          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <File className="h-4 w-4" />
            Real-time file monitoring active
          </div>
        </motion.div>

        {/* Main content */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, delay: 0.2 }}
          className="grid grid-cols-1 lg:grid-cols-2 gap-6"
        >
          {/* File Tree */}
          <div className="space-y-4">
            <div className="flex items-center gap-2">
              <FolderOpen className="h-5 w-5" />
              <h2 className="text-lg font-semibold">File Tree</h2>
              {showBulkOps && (
                <Badge variant="secondary">
                  Selection mode enabled
                </Badge>
              )}
            </div>
            
            <FileTree
              snapshotId={selectedSnapshot}
              selectedFile={selectedFile}
              onFileSelect={handleFileSelect}
              bulkSelectMode={showBulkOps}
              selectedFiles={selectedFiles}
              onBulkSelect={handleBulkSelect}
              changedFiles={changedFiles}
            />
          </div>

          {/* File Viewer */}
          <div className="space-y-4">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2">
                <FileText className="h-5 w-5" />
                <h2 className="text-lg font-semibold">File Viewer</h2>
                {unsavedChanges && (
                  <Badge variant="outline" className="text-orange-600">
                    Modified
                  </Badge>
                )}
              </div>
              
              {selectedFile && (
                <Button
                  variant="outline"
                  size="sm"
                  onClick={handleFileSave}
                  disabled={!unsavedChanges}
                >
                  Save Changes
                </Button>
              )}
            </div>
            
            <FileViewer
              file={selectedFile}
              snapshotId={selectedSnapshot}
              onChange={handleFileChange}
              onSave={handleFileSave}
            />
          </div>
        </motion.div>

        {/* Bulk Operations */}
        <AnimatePresence>
          {showBulkOps && selectedFiles.size > 0 && (
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: 20 }}
            >
              <BulkOperations
                selectedFiles={selectedFiles}
                onClearSelection={handleClearSelection}
                snapshotId={selectedSnapshot}
              />
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </DashboardLayout>
  )
}
