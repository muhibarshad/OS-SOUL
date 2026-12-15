'use client'

import { useEffect, useMemo, useState } from 'react'
import { motion, AnimatePresence } from 'framer-motion'
import { AlertTriangle, CheckSquare, FileText, FolderOpen, X } from 'lucide-react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { FileTree } from '@/components/files/file-tree'
import { FileViewer } from '@/components/files/file-viewer'
import { BulkOperations } from '@/components/files/bulk-operations'
import { ConnectionStatus } from '@/components/shared/connection-status'
import { Button } from '@/components/ui/button'
import { Card, CardContent } from '@/components/ui/card'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Badge } from '@/components/ui/badge'
import { useFileTree, useSnapshots } from '@/hooks/use-api'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import type { FileTreeNode } from '@/types'
import { format } from 'date-fns'

function findNode(nodes: FileTreeNode[] | undefined, path: string): FileTreeNode | null {
  for (const n of nodes ?? []) {
    if (n.path === path) return n
    const hit = findNode(n.children, path)
    if (hit) return hit
  }
  return null
}

export default function FilesPage() {
  const { data: snapshots } = useSnapshots()
  const { lastMessage, demo } = useWebSocketContext()

  const [chosenSnapshot, setChosenSnapshot] = useState<string | undefined>()
  const [selectedPath, setSelectedPath] = useState<string | null>(null)
  const [selectedFiles, setSelectedFiles] = useState<string[]>([])
  const [multiSelect, setMultiSelect] = useState(false)
  const [dirty, setDirty] = useState(false)
  const [changedFiles, setChangedFiles] = useState<Set<string>>(new Set())

  // Deep links from the snapshot page: /files?snapshot=<id>&path=<path>
  useEffect(() => {
    const params = new URLSearchParams(window.location.search)
    const snap = params.get('snapshot')
    const path = params.get('path')
    if (snap) setChosenSnapshot(snap)
    if (path) setSelectedPath(path)
  }, [])

  const snapshotId = chosenSnapshot ?? snapshots?.[0]?.id
  const { data: tree } = useFileTree(snapshotId)
  const selectedNode = useMemo(() => (selectedPath ? findNode(tree, selectedPath) : null), [tree, selectedPath])

  // Live file_changed events mark files that now differ on disk.
  useEffect(() => {
    if (lastMessage?.type !== 'file_changed') return
    const path = lastMessage.data.path
    setChangedFiles((prev) => new Set(prev).add(path))
  }, [lastMessage])

  const confirmDiscard = () => !dirty || window.confirm('You have unsaved edits to a file on disk. Discard them?')

  const handleFileSelect = (path: string) => {
    if (path !== selectedPath && !confirmDiscard()) return
    setDirty(false)
    setSelectedPath(path)
  }

  const handleSnapshotChange = (id: string) => {
    if (!confirmDiscard()) return
    setDirty(false)
    setChosenSnapshot(id)
    setSelectedFiles([])
  }

  const toggleFile = (path: string) =>
    setSelectedFiles((prev) => (prev.includes(path) ? prev.filter((p) => p !== path) : [...prev, path]))

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <motion.div
          initial={{ opacity: 0, y: -20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5 }}
          className="flex items-center justify-between"
        >
          <div>
            <h1 className="text-3xl font-bold tracking-tight">Files</h1>
            <p className="text-muted-foreground">Browse captured dotfiles, compare them with disk and restore them</p>
          </div>
          <div className="flex items-center gap-3">
            {changedFiles.size > 0 && (
              <Badge variant="secondary" className="gap-2" title={Array.from(changedFiles).join('\n')}>
                <AlertTriangle className="h-3 w-3" />
                {changedFiles.size} changed on disk{demo ? ' (simulated)' : ''}
                <button type="button" onClick={() => setChangedFiles(new Set())} aria-label="Clear changed markers">
                  <X className="h-3 w-3" />
                </button>
              </Badge>
            )}
            <ConnectionStatus />
          </div>
        </motion.div>

        <div className="flex flex-wrap items-center gap-4">
          <Select value={snapshotId ?? ''} onValueChange={handleSnapshotChange}>
            <SelectTrigger className="w-80">
              <SelectValue placeholder={snapshots?.length === 0 ? 'No snapshots yet' : 'Select snapshot'} />
            </SelectTrigger>
            <SelectContent>
              {snapshots?.map((s) => (
                <SelectItem key={s.id} value={s.id}>
                  {s.message || s.id.slice(0, 12)} · {s.machine_name} · {format(new Date(s.timestamp), 'MMM d, HH:mm')}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              setMultiSelect(!multiSelect)
              setSelectedFiles([])
            }}
            className="gap-2"
          >
            {multiSelect ? <X className="h-4 w-4" /> : <CheckSquare className="h-4 w-4" />}
            {multiSelect ? 'Cancel selection' : 'Select several'}
          </Button>
        </div>

        <div className="grid grid-cols-1 gap-6 lg:grid-cols-5">
          <Card className="lg:col-span-2">
            <CardContent className="p-0">
              <div className="flex items-center gap-2 border-b px-4 py-3">
                <FolderOpen className="h-4 w-4" />
                <h2 className="font-semibold">Tracked files</h2>
              </div>
              <div className="max-h-[640px] overflow-auto">
                <FileTree
                  snapshotId={snapshotId}
                  selectedFile={selectedPath ?? undefined}
                  onFileSelect={handleFileSelect}
                  selectedFiles={selectedFiles}
                  onFileToggle={toggleFile}
                  multiSelect={multiSelect}
                  changedFiles={changedFiles}
                />
              </div>
            </CardContent>
          </Card>

          <Card className="lg:col-span-3">
            <CardContent className="p-0">
              {snapshotId && selectedPath && selectedNode ? (
                <FileViewer
                  key={`${snapshotId}:${selectedPath}`}
                  snapshotId={snapshotId}
                  filePath={selectedPath}
                  fileNode={selectedNode}
                  onClose={() => {
                    if (!confirmDiscard()) return
                    setDirty(false)
                    setSelectedPath(null)
                  }}
                  onDirtyChange={setDirty}
                />
              ) : (
                <div className="flex h-96 items-center justify-center text-center text-muted-foreground">
                  <div>
                    <FileText className="mx-auto mb-4 h-12 w-12 opacity-50" />
                    <p>{selectedPath ? `${selectedPath} is not in this snapshot` : 'Select a file to view it'}</p>
                  </div>
                </div>
              )}
            </CardContent>
          </Card>
        </div>

        <AnimatePresence>
          {multiSelect && selectedFiles.length > 0 && snapshotId && (
            <BulkOperations
              snapshotId={snapshotId}
              selectedFiles={selectedFiles}
              onClearSelection={() => setSelectedFiles([])}
              onClose={() => {
                setMultiSelect(false)
                setSelectedFiles([])
              }}
            />
          )}
        </AnimatePresence>
      </div>
    </DashboardLayout>
  )
}
