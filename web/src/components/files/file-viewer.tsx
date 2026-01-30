"use client"
"use client"
'use client'

import { useState, useEffect } from 'react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { useFileContent, useFileHistory } from '@/hooks/use-api'
import { udsClient } from '@/lib/api'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { motion } from 'framer-motion'
import { formatDistanceToNow, format } from 'date-fns'
import { toast } from 'sonner'
import { 
  Edit, 
  Save, 
  X, 
  Download, 
  RotateCcw, 
  History, 
  FileText,
  Binary,
  Hash,
  Calendar,
  HardDrive,
  Eye,
  EyeOff
} from 'lucide-react'
import { FileTreeNode } from '@/types'
import dynamic from 'next/dynamic'

// Dynamically import Monaco Editor to avoid SSR issues
const MonacoEditor = dynamic(() => import('@monaco-editor/react'), {
  ssr: false,
  loading: () => <div className="h-96 flex items-center justify-center">Loading editor...</div>
})

interface FileViewerProps {
  snapshotId: string
  filePath: string
  fileNode: FileTreeNode
  onClose: () => void
}

const getLanguageFromPath = (path: string): string => {
  const ext = path.split('.').pop()?.toLowerCase()
  const languageMap: Record<string, string> = {
    'js': 'javascript',
    'jsx': 'javascript',
    'ts': 'typescript',
    'tsx': 'typescript',
    'py': 'python',
    'java': 'java',
    'cpp': 'cpp',
    'c': 'c',
    'rs': 'rust',
    'go': 'go',
    'php': 'php',
    'rb': 'ruby',
    'json': 'json',
    'yml': 'yaml',
    'yaml': 'yaml',
    'toml': 'toml',
    'xml': 'xml',
    'html': 'html',
    'css': 'css',
    'scss': 'scss',
    'sass': 'sass',
    'md': 'markdown',
    'sql': 'sql',
    'sh': 'shell',
    'bash': 'shell',
    'dockerfile': 'dockerfile',
    'env': 'shell'
  }
  return languageMap[ext || ''] || 'plaintext'
}

const formatFileSize = (bytes: number): string => {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i]
}

export function FileViewer({ snapshotId, filePath, fileNode, onClose }: FileViewerProps) {
  const { data: fileContent, isLoading, error } = useFileContent(snapshotId, filePath)
  const { data: fileHistory } = useFileHistory(snapshotId, filePath)
  const [isEditing, setIsEditing] = useState(false)
  const [editedContent, setEditedContent] = useState('')
  const [hasUnsavedChanges, setHasUnsavedChanges] = useState(false)
  const [showMinimap, setShowMinimap] = useState(true)
  const [wordWrap, setWordWrap] = useState(false)
  const queryClient = useQueryClient()

  const saveFileMutation = useMutation({
    mutationFn: (content: string) => udsClient.updateFileContent(snapshotId, filePath, content),
    onSuccess: () => {
      toast.success('File saved successfully')
      setIsEditing(false)
      setHasUnsavedChanges(false)
      queryClient.invalidateQueries({ queryKey: ['file-content', snapshotId, filePath] })
      // Clear localStorage draft
      localStorage.removeItem(`draft_${snapshotId}_${filePath}`)
    },
    onError: (error) => {
      toast.error('Failed to save file', {
        description: error.message,
      })
    },
  })

  const restoreFileMutation = useMutation({
    mutationFn: () => udsClient.restoreFile(snapshotId, filePath),
    onSuccess: () => {
      toast.success('File restored to system')
    },
    onError: (error) => {
      toast.error('Failed to restore file', {
        description: error.message,
      })
    },
  })

  // Load draft from localStorage
  useEffect(() => {
    if (fileContent && !isEditing) {
      const draftKey = `draft_${snapshotId}_${filePath}`
      const draft = localStorage.getItem(draftKey)
      if (draft && draft !== fileContent.content) {
        setEditedContent(draft)
        setHasUnsavedChanges(true)
      } else {
        setEditedContent(fileContent.content)
      }
    }
  }, [fileContent, snapshotId, filePath, isEditing])

  // Save draft to localStorage
  useEffect(() => {
    if (isEditing && editedContent !== fileContent?.content) {
      const draftKey = `draft_${snapshotId}_${filePath}`
      localStorage.setItem(draftKey, editedContent)
      setHasUnsavedChanges(true)
    }
  }, [editedContent, fileContent?.content, isEditing, snapshotId, filePath])

  const handleEdit = () => {
    setIsEditing(true)
    setEditedContent(fileContent?.content || '')
  }

  const handleSave = () => {
    saveFileMutation.mutate(editedContent)
  }

  const handleDiscardChanges = () => {
    setEditedContent(fileContent?.content || '')
    setIsEditing(false)
    setHasUnsavedChanges(false)
    localStorage.removeItem(`draft_${snapshotId}_${filePath}`)
  }

  const handleDownload = async () => {
    try {
      const blob = await udsClient.downloadFile(snapshotId, filePath)
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      a.download = fileNode.name
      document.body.appendChild(a)
      a.click()
      document.body.removeChild(a)
      URL.revokeObjectURL(url)
      toast.success('File downloaded')
    } catch (err) {
      toast.error('Failed to download file', {
        description: err instanceof Error ? err.message : 'Unknown error'
      })
    }
  }

  const handleRestore = () => {
    if (confirm(`Are you sure you want to restore "${fileNode.name}" to your system?`)) {
      restoreFileMutation.mutate()
    }
  }

  if (isLoading) {
    return (
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        className="h-full flex flex-col"
      >
        <div className="flex items-center justify-between p-4 border-b">
          <Skeleton className="h-6 w-48" />
          <Skeleton className="h-8 w-8" />
        </div>
        <div className="flex-1 p-4">
          <Skeleton className="h-full w-full" />
        </div>
      </motion.div>
    )
  }

  if (error || !fileContent) {
    return (
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        className="h-full flex flex-col"
      >
        <div className="flex items-center justify-between p-4 border-b">
          <h2 className="text-lg font-semibold">Error Loading File</h2>
          <Button variant="ghost" size="sm" onClick={onClose}>
            <X className="h-4 w-4" />
          </Button>
        </div>
        <div className="flex-1 flex items-center justify-center">
          <div className="text-center text-muted-foreground">
            <FileText className="h-12 w-12 mx-auto mb-4 opacity-50" />
            <p>Failed to load file content</p>
            <p className="text-sm">{error?.message}</p>
          </div>
        </div>
      </motion.div>
    )
  }

  const isImage = fileContent.mime_type.startsWith('image/')
  const isText = !fileContent.is_binary
  const language = getLanguageFromPath(filePath)

  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      className="h-full flex flex-col"
    >
      {/* Header */}
      <div className="flex items-center justify-between p-4 border-b">
        <div className="flex items-center gap-2">
          <FileText className="h-5 w-5" />
          <h2 className="text-lg font-semibold truncate">{fileNode.name}</h2>
          {hasUnsavedChanges && (
            <Badge variant="secondary" className="text-xs">
              Unsaved
            </Badge>
          )}
        </div>
        <div className="flex items-center gap-2">
          {isText && !isEditing && (
            <Button variant="outline" size="sm" onClick={handleEdit}>
              <Edit className="h-4 w-4 mr-2" />
              Edit
            </Button>
          )}
          {isEditing && (
            <>
              <Button 
                variant="outline" 
                size="sm" 
                onClick={handleDiscardChanges}
                disabled={saveFileMutation.isPending}
              >
                <X className="h-4 w-4 mr-2" />
                Discard
              </Button>
              <Button 
                size="sm" 
                onClick={handleSave}
                disabled={saveFileMutation.isPending || !hasUnsavedChanges}
              >
                <Save className="h-4 w-4 mr-2" />
                {saveFileMutation.isPending ? 'Saving...' : 'Save'}
              </Button>
            </>
          )}
          <Button variant="outline" size="sm" onClick={handleDownload}>
            <Download className="h-4 w-4" />
          </Button>
          <Button variant="outline" size="sm" onClick={handleRestore}>
            <RotateCcw className="h-4 w-4" />
          </Button>
          <Button variant="ghost" size="sm" onClick={onClose}>
            <X className="h-4 w-4" />
          </Button>
        </div>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-hidden">
        <Tabs defaultValue="content" className="h-full flex flex-col">
          <TabsList className="mx-4 mt-2">
            <TabsTrigger value="content">Content</TabsTrigger>
            <TabsTrigger value="metadata">Metadata</TabsTrigger>
            {fileHistory && fileHistory.length > 0 && (
              <TabsTrigger value="history">History</TabsTrigger>
            )}
          </TabsList>

          <TabsContent value="content" className="flex-1 mt-2 mx-4 mb-4">
            <Card className="h-full">
              <CardContent className="p-0 h-full">
                {isImage ? (
                  <div className="h-full flex items-center justify-center p-4">
                    {/* eslint-disable-next-line @next/next/no-img-element */}
                    <img
                      src={`data:${fileContent.mime_type};base64,${btoa(fileContent.content)}`}
                      alt={fileNode.name}
                      className="max-w-full max-h-full object-contain"
                    />
                  </div>
                ) : isText ? (
                  <div className="h-full flex flex-col">
                    {/* Editor Controls */}
                    {isEditing && (
                      <div className="flex items-center gap-2 p-2 border-b bg-muted/50">
                        <Button
                          variant="ghost"
                          size="sm"
                          onClick={() => setShowMinimap(!showMinimap)}
                        >
                          {showMinimap ? <EyeOff className="h-3 w-3 mr-1" /> : <Eye className="h-3 w-3 mr-1" />}
                          Minimap
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          onClick={() => setWordWrap(!wordWrap)}
                        >
                          Word Wrap
                        </Button>
                        <div className="flex-1" />
                        <Badge variant="outline" className="text-xs">
                          {language}
                        </Badge>
                      </div>
                    )}
                    
                    {/* Monaco Editor */}
                    <div className="flex-1">
                      <MonacoEditor
                        height="100%"
                        language={language}
                        value={isEditing ? editedContent : fileContent.content}
                        onChange={(value) => setEditedContent(value || '')}
                        options={{
                          readOnly: !isEditing,
                          minimap: { enabled: showMinimap },
                          wordWrap: wordWrap ? 'on' : 'off',
                          lineNumbers: 'on',
                          scrollBeyondLastLine: false,
                          automaticLayout: true,
                          theme: 'vs-dark', // You can make this dynamic based on theme
                          fontSize: 14,
                          tabSize: 2,
                          insertSpaces: true,
                          detectIndentation: true,
                          folding: true,
                          foldingHighlight: true,
                          showFoldingControls: 'always',
                          matchBrackets: 'always',
                          renderWhitespace: 'selection',
                          cursorBlinking: 'smooth',
                          cursorSmoothCaretAnimation: 'on',
                          smoothScrolling: true,
                          contextmenu: true,
                          mouseWheelZoom: true,
                          quickSuggestions: isEditing,
                          suggestOnTriggerCharacters: isEditing,
                          acceptSuggestionOnEnter: isEditing ? 'on' : 'off',
                          hover: { enabled: true },
                          parameterHints: { enabled: isEditing },
                          formatOnPaste: isEditing,
                          formatOnType: isEditing
                        }}
                      />
                    </div>
                  </div>
                ) : (
                  <div className="h-full flex items-center justify-center">
                    <div className="text-center text-muted-foreground">
                      <Binary className="h-12 w-12 mx-auto mb-4 opacity-50" />
                      <p>Binary file cannot be previewed</p>
                      <p className="text-sm">Size: {formatFileSize(fileContent.size)}</p>
                      <Button variant="outline" className="mt-4" onClick={handleDownload}>
                        <Download className="h-4 w-4 mr-2" />
                        Download to view
                      </Button>
                    </div>
                  </div>
                )}
              </CardContent>
            </Card>
          </TabsContent>

          <TabsContent value="metadata" className="flex-1 mt-2 mx-4 mb-4">
            <Card>
              <CardHeader>
                <CardTitle>File Metadata</CardTitle>
              </CardHeader>
              <CardContent className="space-y-4">
                <div className="grid grid-cols-2 gap-4">
                  <div className="flex items-center gap-2">
                    <FileText className="h-4 w-4 text-muted-foreground" />
                    <div>
                      <p className="text-sm text-muted-foreground">Path</p>
                      <code className="text-sm">{filePath}</code>
                    </div>
                  </div>
                  <div className="flex items-center gap-2">
                    <HardDrive className="h-4 w-4 text-muted-foreground" />
                    <div>
                      <p className="text-sm text-muted-foreground">Size</p>
                      <p className="font-medium">{formatFileSize(fileContent.size)}</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-2">
                    <Calendar className="h-4 w-4 text-muted-foreground" />
                    <div>
                      <p className="text-sm text-muted-foreground">Last Modified</p>
                      <p className="font-medium">
                        {format(new Date(fileContent.last_modified), 'PPp')}
                      </p>
                      <p className="text-xs text-muted-foreground">
                        {formatDistanceToNow(new Date(fileContent.last_modified), { addSuffix: true })}
                      </p>
                    </div>
                  </div>
                  <div className="flex items-center gap-2">
                    <Hash className="h-4 w-4 text-muted-foreground" />
                    <div>
                      <p className="text-sm text-muted-foreground">SHA-256</p>
                      <code className="text-xs font-mono">{fileContent.hash}</code>
                    </div>
                  </div>
                </div>
                
                <div className="grid grid-cols-2 gap-4">
                  <div>
                    <p className="text-sm text-muted-foreground">MIME Type</p>
                    <Badge variant="outline">{fileContent.mime_type}</Badge>
                  </div>
                  <div>
                    <p className="text-sm text-muted-foreground">Encoding</p>
                    <Badge variant="outline">{fileContent.encoding}</Badge>
                  </div>
                </div>
              </CardContent>
            </Card>
          </TabsContent>

          {fileHistory && fileHistory.length > 0 && (
            <TabsContent value="history" className="flex-1 mt-2 mx-4 mb-4">
              <Card>
                <CardHeader>
                  <CardTitle className="flex items-center gap-2">
                    <History className="h-5 w-5" />
                    Git History
                  </CardTitle>
                </CardHeader>
                <CardContent>
                  <div className="space-y-4">
                    {fileHistory.map((commit: any, index: number) => (
                      <div key={commit.commit} className="flex items-start gap-3 pb-4 border-b last:border-0">
                        <div className="w-2 h-2 rounded-full bg-primary mt-2" />
                        <div className="flex-1">
                          <div className="flex items-center gap-2 mb-1">
                            <code className="text-xs bg-muted px-2 py-1 rounded">
                              {commit.commit.slice(0, 8)}
                            </code>
                            <Badge 
                              variant={commit.changes === 'added' ? 'default' : 
                                     commit.changes === 'modified' ? 'secondary' : 'destructive'}
                              className="text-xs"
                            >
                              {commit.changes}
                            </Badge>
                          </div>
                          <p className="font-medium">{commit.message}</p>
                          <p className="text-sm text-muted-foreground">
                            by {commit.author} • {formatDistanceToNow(new Date(commit.date), { addSuffix: true })}
                          </p>
                        </div>
                      </div>
                    ))}
                  </div>
                </CardContent>
              </Card>
            </TabsContent>
          )}
        </Tabs>
      </div>
    </motion.div>
  )
}