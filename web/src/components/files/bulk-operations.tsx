"use client"
'use client'

import { Button } from '@/components/ui/button'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Progress } from '@/components/ui/progress'
import { udsClient } from '@/lib/api'
import { useMutation } from '@tanstack/react-query'
import { motion, AnimatePresence } from 'framer-motion'
import { useState } from 'react'
import { toast } from 'sonner'
import { 
  Download, 
  RotateCcw, 
  X, 
  FileText, 
  CheckCircle,
  AlertCircle,
  Loader2
} from 'lucide-react'

interface BulkOperationsProps {
  snapshotId: string
  selectedFiles: string[]
  onClearSelection: () => void
  onClose: () => void
}

interface BulkOperationResult {
  file: string
  success: boolean
  error?: string
}

export function BulkOperations({ 
  snapshotId, 
  selectedFiles, 
  onClearSelection, 
  onClose 
}: BulkOperationsProps) {
  const [operationResults, setOperationResults] = useState<BulkOperationResult[]>([])
  const [currentOperation, setCurrentOperation] = useState<string | null>(null)

  const bulkRestoreMutation = useMutation({
    mutationFn: async (files: string[]) => {
      setCurrentOperation('restore')
      setOperationResults([])
      
      const results: BulkOperationResult[] = []
      
      for (let i = 0; i < files.length; i++) {
        const file = files[i]
        try {
          await udsClient.restoreFile(snapshotId, file)
          results.push({ file, success: true })
        } catch (error) {
          results.push({ 
            file, 
            success: false, 
            error: error instanceof Error ? error.message : 'Unknown error'
          })
        }
        setOperationResults([...results])
      }
      
      return results
    },
    onSuccess: (results) => {
      const successCount = results.filter(r => r.success).length
      const failCount = results.filter(r => !r.success).length
      
      if (failCount === 0) {
        toast.success(`Successfully restored ${successCount} files`)
      } else {
        toast.warning(`Restored ${successCount} files, ${failCount} failed`)
      }
      setCurrentOperation(null)
    },
    onError: (error) => {
      toast.error('Bulk restore failed', {
        description: error.message,
      })
      setCurrentOperation(null)
    },
  })

  const bulkDownloadMutation = useMutation({
    mutationFn: async (files: string[]) => {
      setCurrentOperation('download')
      const blob = await udsClient.downloadFiles(snapshotId, files)
      
      // Create download link
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      a.download = `files_${new Date().toISOString().split('T')[0]}.zip`
      document.body.appendChild(a)
      a.click()
      document.body.removeChild(a)
      URL.revokeObjectURL(url)
      
      return blob
    },
    onSuccess: () => {
      toast.success(`Downloaded ${selectedFiles.length} files as ZIP`)
      setCurrentOperation(null)
    },
    onError: (error) => {
      toast.error('Bulk download failed', {
        description: error.message,
      })
      setCurrentOperation(null)
    },
  })

  const handleBulkRestore = () => {
    if (confirm(`Are you sure you want to restore ${selectedFiles.length} files to your system?`)) {
      bulkRestoreMutation.mutate(selectedFiles)
    }
  }

  const handleBulkDownload = () => {
    bulkDownloadMutation.mutate(selectedFiles)
  }

  const getProgress = () => {
    if (!currentOperation || operationResults.length === 0) return 0
    return (operationResults.length / selectedFiles.length) * 100
  }

  const isOperationRunning = bulkRestoreMutation.isPending || bulkDownloadMutation.isPending

  return (
    <AnimatePresence>
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        exit={{ opacity: 0, y: 20 }}
        className="fixed bottom-6 right-6 w-96 max-w-[calc(100vw-3rem)]"
      >
        <Card className="shadow-lg border-2">
          <CardHeader className="pb-3">
            <div className="flex items-center justify-between">
              <CardTitle className="text-lg flex items-center gap-2">
                <FileText className="h-5 w-5" />
                Bulk Operations
              </CardTitle>
              <Button variant="ghost" size="sm" onClick={onClose}>
                <X className="h-4 w-4" />
              </Button>
            </div>
          </CardHeader>
          <CardContent className="space-y-4">
            {/* Selection Summary */}
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2">
                <Badge variant="secondary">
                  {selectedFiles.length} files selected
                </Badge>
              </div>
              <Button 
                variant="ghost" 
                size="sm" 
                onClick={onClearSelection}
                disabled={isOperationRunning}
              >
                Clear Selection
              </Button>
            </div>

            {/* Operation Progress */}
            {currentOperation && (
              <motion.div
                initial={{ opacity: 0, height: 0 }}
                animate={{ opacity: 1, height: 'auto' }}
                className="space-y-2"
              >
                <div className="flex items-center justify-between text-sm">
                  <span className="capitalize">{currentOperation}ing files...</span>
                  <span>{operationResults.length}/{selectedFiles.length}</span>
                </div>
                <Progress value={getProgress()} className="h-2" />
              </motion.div>
            )}

            {/* Operation Results */}
            {operationResults.length > 0 && !isOperationRunning && (
              <motion.div
                initial={{ opacity: 0, height: 0 }}
                animate={{ opacity: 1, height: 'auto' }}
                className="max-h-32 overflow-y-auto space-y-1"
              >
                {operationResults.map((result, index) => (
                  <div key={index} className="flex items-center gap-2 text-sm">
                    {result.success ? (
                      <CheckCircle className="h-3 w-3 text-green-500 flex-shrink-0" />
                    ) : (
                      <AlertCircle className="h-3 w-3 text-red-500 flex-shrink-0" />
                    )}
                    <span className="truncate flex-1" title={result.file}>
                      {result.file.split('/').pop()}
                    </span>
                    {!result.success && result.error && (
                      <span className="text-xs text-red-500" title={result.error}>
                        Error
                      </span>
                    )}
                  </div>
                ))}
              </motion.div>
            )}

            {/* Action Buttons */}
            <div className="flex gap-2">
              <Button
                variant="outline"
                className="flex-1"
                onClick={handleBulkDownload}
                disabled={isOperationRunning || selectedFiles.length === 0}
              >
                {bulkDownloadMutation.isPending ? (
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                ) : (
                  <Download className="h-4 w-4 mr-2" />
                )}
                Download ZIP
              </Button>
              <Button
                className="flex-1"
                onClick={handleBulkRestore}
                disabled={isOperationRunning || selectedFiles.length === 0}
              >
                {bulkRestoreMutation.isPending ? (
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                ) : (
                  <RotateCcw className="h-4 w-4 mr-2" />
                )}
                Restore All
              </Button>
            </div>

            {/* File List Preview */}
            {selectedFiles.length > 0 && !isOperationRunning && (
              <motion.div
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                className="border-t pt-3"
              >
                <p className="text-xs text-muted-foreground mb-2">Selected files:</p>
                <div className="max-h-20 overflow-y-auto space-y-1">
                  {selectedFiles.slice(0, 5).map((file, index) => (
                    <div key={index} className="text-xs text-muted-foreground truncate">
                      {file}
                    </div>
                  ))}
                  {selectedFiles.length > 5 && (
                    <div className="text-xs text-muted-foreground">
                      ... and {selectedFiles.length - 5} more
                    </div>
                  )}
                </div>
              </motion.div>
            )}
          </CardContent>
        </Card>
      </motion.div>
    </AnimatePresence>
  )
}