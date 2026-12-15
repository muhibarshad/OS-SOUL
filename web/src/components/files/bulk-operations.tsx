'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import { toast } from 'sonner'
import { CheckCircle, FileText, Loader2, RotateCcw, X } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { useRestoreFiles } from '@/hooks/use-api'
import type { FilesRestoreResult } from '@/types'

interface BulkOperationsProps {
  snapshotId: string
  selectedFiles: string[]
  onClearSelection: () => void
  onClose: () => void
}

/** Restore several files from a snapshot with one POST /files/restore call. */
export function BulkOperations({ snapshotId, selectedFiles, onClearSelection, onClose }: BulkOperationsProps) {
  const restoreFiles = useRestoreFiles()
  const [result, setResult] = useState<FilesRestoreResult | null>(null)

  const handleRestore = () => {
    if (!confirm(`Overwrite ${selectedFiles.length} file(s) on this machine with the snapshot versions? Current files are backed up first.`)) {
      return
    }
    restoreFiles.mutate(
      { snapshot_id: snapshotId, paths: selectedFiles, create_backups: true },
      {
        onSuccess: (res) => {
          setResult(res)
          toast.success(`Restored ${res.restored.length} file(s)`)
        },
        onError: (e) => toast.error('Restore failed', { description: e.message }),
      },
    )
  }

  return (
    <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: 20 }}>
      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <CardTitle className="flex items-center gap-2 text-base">
            <FileText className="h-4 w-4" />
            {selectedFiles.length} file(s) selected
          </CardTitle>
          <Button variant="ghost" size="sm" onClick={onClose}>
            <X className="h-4 w-4" />
          </Button>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="flex max-h-32 flex-wrap gap-1 overflow-auto">
            {selectedFiles.map((f) => (
              <Badge key={f} variant="secondary" className="font-mono text-xs">
                {f}
              </Badge>
            ))}
          </div>

          {result && (
            <div className="flex items-start gap-2 rounded-md border border-green-200 bg-green-50 p-3 text-sm text-green-800 dark:border-green-900 dark:bg-green-950/40 dark:text-green-300">
              <CheckCircle className="mt-0.5 h-4 w-4 shrink-0" />
              <div>
                Restored {result.restored.length} file(s).
                {result.backup_dir && (
                  <>
                    {' '}
                    Backups in <code className="font-mono">{result.backup_dir}</code>.
                  </>
                )}
              </div>
            </div>
          )}

          <div className="flex gap-2">
            <Button onClick={handleRestore} disabled={restoreFiles.isPending || selectedFiles.length === 0}>
              {restoreFiles.isPending ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <RotateCcw className="mr-2 h-4 w-4" />}
              Restore to this machine
            </Button>
            <Button
              variant="outline"
              onClick={() => {
                setResult(null)
                onClearSelection()
              }}
            >
              Clear selection
            </Button>
          </div>
        </CardContent>
      </Card>
    </motion.div>
  )
}
