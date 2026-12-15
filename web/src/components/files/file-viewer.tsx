'use client'

import { useState } from 'react'
import dynamic from 'next/dynamic'
import { useTheme } from 'next-themes'
import { motion } from 'framer-motion'
import { formatDistanceToNow, format } from 'date-fns'
import { toast } from 'sonner'
import {
  Binary,
  Calendar,
  Download,
  Edit,
  FileText,
  HardDrive,
  Hash,
  History,
  RotateCcw,
  Save,
  X,
} from 'lucide-react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { useFileContent, useFileHistory, useLiveFile, useRestoreFiles, useWriteLiveFile } from '@/hooks/use-api'
import { udsClient } from '@/lib/api'
import type { FileContent, FileTreeNode } from '@/types'

// Monaco touches window; load it on the client only.
const MonacoEditor = dynamic(() => import('@monaco-editor/react'), {
  ssr: false,
  loading: () => <div className="flex h-96 items-center justify-center text-sm text-muted-foreground">Loading editor...</div>,
})

interface FileViewerProps {
  snapshotId: string
  filePath: string
  fileNode: FileTreeNode
  onClose: () => void
  onDirtyChange?: (dirty: boolean) => void
}

const LANGUAGES: Record<string, string> = {
  js: 'javascript', jsx: 'javascript', ts: 'typescript', tsx: 'typescript', py: 'python', rs: 'rust', go: 'go',
  rb: 'ruby', json: 'json', yml: 'yaml', yaml: 'yaml', toml: 'ini', ini: 'ini', xml: 'xml', html: 'html', css: 'css',
  md: 'markdown', sql: 'sql', sh: 'shell', bash: 'shell', zsh: 'shell', lua: 'lua', conf: 'ini',
}

export function getLanguageFromPath(path: string): string {
  const name = path.split('/').pop() ?? ''
  if (/^\.(bash|zsh)(rc|_profile|_aliases)$|^\.profile$/.test(name)) return 'shell'
  if (name === '.gitconfig' || name === 'config') return 'ini'
  const ext = name.includes('.') ? name.split('.').pop()?.toLowerCase() : undefined
  return (ext && LANGUAGES[ext]) || 'plaintext'
}

const formatFileSize = (bytes: number): string => {
  if (!bytes) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.min(sizes.length - 1, Math.floor(Math.log(bytes) / Math.log(k)))
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(1))} ${sizes[i]}`
}

function CodeView({
  content,
  path,
  readOnly,
  onChange,
}: {
  content: string
  path: string
  readOnly: boolean
  onChange?: (value: string) => void
}) {
  const { resolvedTheme } = useTheme()
  return (
    <MonacoEditor
      height="420px"
      language={getLanguageFromPath(path)}
      value={content}
      theme={resolvedTheme === 'dark' ? 'vs-dark' : 'light'}
      onChange={(value) => onChange?.(value ?? '')}
      options={{
        readOnly,
        minimap: { enabled: false },
        lineNumbers: 'on',
        scrollBeyondLastLine: false,
        automaticLayout: true,
        fontSize: 13,
        tabSize: 2,
        wordWrap: 'on',
        renderWhitespace: 'selection',
      }}
    />
  )
}

function BinaryNotice({ file, onDownload }: { file: FileContent; onDownload?: () => void }) {
  return (
    <div className="flex h-64 items-center justify-center">
      <div className="text-center text-muted-foreground">
        <Binary className="mx-auto mb-4 h-12 w-12 opacity-50" />
        <p>Binary file cannot be previewed</p>
        <p className="text-sm">Size: {formatFileSize(file.size)}</p>
        {onDownload && (
          <Button variant="outline" className="mt-4" onClick={onDownload}>
            <Download className="mr-2 h-4 w-4" />
            Download
          </Button>
        )}
      </div>
    </div>
  )
}

export function FileViewer({ snapshotId, filePath, fileNode, onClose, onDirtyChange }: FileViewerProps) {
  const { data: fileContent, isPending, error } = useFileContent(snapshotId, filePath)
  const { data: fileHistory } = useFileHistory(snapshotId, filePath)
  const [tab, setTab] = useState('snapshot')
  const live = useLiveFile(filePath, tab === 'disk')
  const writeLive = useWriteLiveFile()
  const restoreFiles = useRestoreFiles()
  const [draft, setDraft] = useState<string | null>(null)

  const setDirty = (value: string | null) => {
    setDraft(value)
    onDirtyChange?.(value !== null && value !== live.data?.content)
  }

  const handleDownload = async () => {
    try {
      const blob = await udsClient.downloadSnapshotFile(snapshotId, filePath)
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      a.download = fileNode.name.replace(/^\./, '_.')
      document.body.appendChild(a)
      a.click()
      a.remove()
      URL.revokeObjectURL(url)
    } catch (err) {
      toast.error('Failed to download file', { description: err instanceof Error ? err.message : String(err) })
    }
  }

  const handleRestore = () => {
    if (!confirm(`Overwrite ${filePath} on this machine with the version from this snapshot? The current file is backed up first.`)) return
    restoreFiles.mutate(
      { snapshot_id: snapshotId, paths: [filePath], create_backups: true },
      {
        onSuccess: (res) =>
          toast.success(`Restored ${filePath}`, {
            description: res.backup_dir ? `Previous version saved in ${res.backup_dir}` : undefined,
          }),
        onError: (e) => toast.error('Failed to restore file', { description: e.message }),
      },
    )
  }

  const handleSaveLive = () => {
    if (draft === null) return
    writeLive.mutate(
      { path: filePath, content: draft },
      {
        onSuccess: () => {
          toast.success(`Saved ${filePath}`)
          setDirty(null)
        },
        onError: (e) => toast.error('Failed to save file', { description: e.message }),
      },
    )
  }

  if (isPending) {
    return (
      <div className="flex h-full flex-col">
        <div className="flex items-center justify-between border-b p-4">
          <Skeleton className="h-6 w-48" />
          <Skeleton className="h-8 w-8" />
        </div>
        <div className="p-4">
          <Skeleton className="h-96 w-full" />
        </div>
      </div>
    )
  }

  if (error || !fileContent) {
    return (
      <div className="flex h-full flex-col">
        <div className="flex items-center justify-between border-b p-4">
          <h2 className="text-lg font-semibold">Error loading file</h2>
          <Button variant="ghost" size="sm" onClick={onClose}>
            <X className="h-4 w-4" />
          </Button>
        </div>
        <div className="flex flex-1 items-center justify-center p-8 text-center text-muted-foreground">
          <div>
            <FileText className="mx-auto mb-4 h-12 w-12 opacity-50" />
            <p>Failed to load file content</p>
            <p className="text-sm">{error?.message}</p>
          </div>
        </div>
      </div>
    )
  }

  const liveFile = live.data
  const liveChanged = !!liveFile && !liveFile.is_binary && liveFile.hash !== fileContent.hash

  return (
    <motion.div initial={{ opacity: 0 }} animate={{ opacity: 1 }} className="flex h-full flex-col">
      <div className="flex items-center justify-between gap-2 border-b p-4">
        <div className="flex min-w-0 items-center gap-2">
          <FileText className="h-5 w-5 shrink-0" />
          <h2 className="truncate font-mono text-base font-semibold" title={filePath}>
            {filePath}
          </h2>
          {draft !== null && (
            <Badge variant="secondary" className="text-xs">
              Unsaved
            </Badge>
          )}
        </div>
        <div className="flex shrink-0 items-center gap-2">
          <Button variant="outline" size="sm" onClick={handleDownload} title="Download the snapshot version">
            <Download className="h-4 w-4" />
          </Button>
          <Button
            variant="outline"
            size="sm"
            onClick={handleRestore}
            disabled={restoreFiles.isPending}
            title="Restore this version onto the machine"
          >
            <RotateCcw className="mr-1 h-4 w-4" />
            Restore
          </Button>
          <Button variant="ghost" size="sm" onClick={onClose}>
            <X className="h-4 w-4" />
          </Button>
        </div>
      </div>

      <Tabs value={tab} onValueChange={setTab} className="flex flex-1 flex-col">
        <TabsList className="mx-4 mt-2 w-fit">
          <TabsTrigger value="snapshot">In snapshot</TabsTrigger>
          <TabsTrigger value="disk">On disk now</TabsTrigger>
          <TabsTrigger value="metadata">Metadata</TabsTrigger>
          <TabsTrigger value="history">History{fileHistory?.length ? ` (${fileHistory.length})` : ''}</TabsTrigger>
        </TabsList>

        <TabsContent value="snapshot" className="mx-4 mb-4 mt-2">
          <Card>
            <CardContent className="p-0">
              {fileContent.is_binary ? (
                <BinaryNotice file={fileContent} onDownload={handleDownload} />
              ) : (
                <CodeView content={fileContent.content} path={filePath} readOnly />
              )}
            </CardContent>
          </Card>
          <p className="mt-2 text-xs text-muted-foreground">Snapshot content is read-only. Edit the live file in the On disk tab.</p>
        </TabsContent>

        <TabsContent value="disk" className="mx-4 mb-4 mt-2 space-y-2">
          {live.isPending ? (
            <Skeleton className="h-96 w-full" />
          ) : live.error || !liveFile ? (
            <Card>
              <CardContent className="py-10 text-center text-sm text-muted-foreground">
                {live.error?.message ?? 'This file does not exist on this machine.'}
              </CardContent>
            </Card>
          ) : (
            <>
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs text-muted-foreground">
                  {liveChanged ? 'Differs from the snapshot version.' : 'Identical to the snapshot version.'}
                </span>
                {!liveFile.is_binary &&
                  (draft === null ? (
                    <Button variant="outline" size="sm" onClick={() => setDirty(liveFile.content)}>
                      <Edit className="mr-1 h-3 w-3" />
                      Edit
                    </Button>
                  ) : (
                    <div className="flex gap-2">
                      <Button variant="outline" size="sm" onClick={() => setDirty(null)} disabled={writeLive.isPending}>
                        <X className="mr-1 h-3 w-3" />
                        Discard
                      </Button>
                      <Button size="sm" onClick={handleSaveLive} disabled={writeLive.isPending || draft === liveFile.content}>
                        <Save className="mr-1 h-3 w-3" />
                        {writeLive.isPending ? 'Saving...' : 'Save to disk'}
                      </Button>
                    </div>
                  ))}
              </div>
              <Card>
                <CardContent className="p-0">
                  {liveFile.is_binary ? (
                    <BinaryNotice file={liveFile} />
                  ) : (
                    <CodeView
                      content={draft ?? liveFile.content}
                      path={filePath}
                      readOnly={draft === null}
                      onChange={(v) => setDirty(v)}
                    />
                  )}
                </CardContent>
              </Card>
            </>
          )}
        </TabsContent>

        <TabsContent value="metadata" className="mx-4 mb-4 mt-2">
          <Card>
            <CardContent className="grid grid-cols-1 gap-4 pt-6 md:grid-cols-2">
              <Meta icon={FileText} label="Path">
                <code className="text-sm">{filePath}</code>
              </Meta>
              <Meta icon={HardDrive} label="Size">
                {formatFileSize(fileContent.size)}
              </Meta>
              <Meta icon={Calendar} label="Last modified">
                {format(new Date(fileContent.last_modified), 'PPp')}
                <span className="block text-xs text-muted-foreground">
                  {formatDistanceToNow(new Date(fileContent.last_modified), { addSuffix: true })}
                </span>
              </Meta>
              <Meta icon={Hash} label="SHA-256">
                <code className="break-all font-mono text-xs">{fileContent.hash}</code>
              </Meta>
              <div className="flex gap-2">
                <Badge variant="outline">{fileContent.mime_type}</Badge>
                <Badge variant="outline">{fileContent.encoding}</Badge>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="history" className="mx-4 mb-4 mt-2">
          <Card>
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <History className="h-5 w-5" />
                Snapshots where this file changed
              </CardTitle>
            </CardHeader>
            <CardContent>
              {!fileHistory?.length ? (
                <p className="text-sm text-muted-foreground">No history recorded.</p>
              ) : (
                <div className="space-y-4">
                  {fileHistory.map((entry) => (
                    <div key={entry.commit} className="flex items-start gap-3 border-b pb-4 last:border-0">
                      <div className="mt-2 h-2 w-2 rounded-full bg-primary" />
                      <div className="flex-1">
                        <div className="mb-1 flex items-center gap-2">
                          <code className="rounded bg-muted px-2 py-1 text-xs">{entry.commit.slice(0, 12)}</code>
                          <Badge
                            variant={entry.changes === 'added' ? 'default' : entry.changes === 'modified' ? 'secondary' : 'destructive'}
                            className="text-xs"
                          >
                            {entry.changes}
                          </Badge>
                        </div>
                        <p className="font-medium">{entry.message}</p>
                        <p className="text-sm text-muted-foreground">
                          {entry.author} · {formatDistanceToNow(new Date(entry.date), { addSuffix: true })}
                        </p>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </motion.div>
  )
}

function Meta({ icon: Icon, label, children }: { icon: typeof FileText; label: string; children: React.ReactNode }) {
  return (
    <div className="flex items-start gap-2">
      <Icon className="mt-0.5 h-4 w-4 text-muted-foreground" />
      <div className="min-w-0">
        <p className="text-sm text-muted-foreground">{label}</p>
        <div className="font-medium">{children}</div>
      </div>
    </div>
  )
}
