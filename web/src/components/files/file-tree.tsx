'use client'

import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { Badge } from '@/components/ui/badge'
import { useFileTree } from '@/hooks/use-api'
import { motion, AnimatePresence } from 'framer-motion'
import { 
  ChevronRight, 
  ChevronDown, 
  Folder, 
  FolderOpen,
  FileText,
  FileCode,
  FileImage,
  FileVideo,
  FileArchive,
  File,
  Search,
  X,
  type LucideIcon,
} from 'lucide-react'
import { FileTreeNode } from '@/types'

interface FileTreeProps {
  snapshotId: string | undefined
  selectedFile?: string
  onFileSelect: (filePath: string, node: FileTreeNode) => void
  selectedFiles: string[]
  onFileToggle: (filePath: string) => void
  multiSelect: boolean
  /** Paths reported changed on disk by the daemon (file_changed events). */
  changedFiles?: Set<string>
}

function containsMatch(node: FileTreeNode, term: string): boolean {
  if (node.name.toLowerCase().includes(term)) return true
  return node.children?.some((c) => containsMatch(c, term)) ?? false
}

const getFileIcon = (fileName: string, isDirectory: boolean) => {
  if (isDirectory) return { icon: Folder, color: 'text-blue-500' }
  
  const ext = fileName.split('.').pop()?.toLowerCase()
  
  const iconMap: Record<string, { icon: LucideIcon, color: string }> = {
    // Code files
    'js': { icon: FileCode, color: 'text-yellow-500' },
    'ts': { icon: FileCode, color: 'text-blue-600' },
    'tsx': { icon: FileCode, color: 'text-blue-600' },
    'jsx': { icon: FileCode, color: 'text-yellow-500' },
    'py': { icon: FileCode, color: 'text-green-500' },
    'java': { icon: FileCode, color: 'text-red-500' },
    'cpp': { icon: FileCode, color: 'text-blue-500' },
    'c': { icon: FileCode, color: 'text-blue-500' },
    'rs': { icon: FileCode, color: 'text-orange-500' },
    'go': { icon: FileCode, color: 'text-cyan-500' },
    'php': { icon: FileCode, color: 'text-purple-500' },
    'rb': { icon: FileCode, color: 'text-red-500' },
    
    // Config files
    'json': { icon: FileCode, color: 'text-yellow-600' },
    'yml': { icon: FileCode, color: 'text-red-400' },
    'yaml': { icon: FileCode, color: 'text-red-400' },
    'toml': { icon: FileCode, color: 'text-orange-400' },
    'xml': { icon: FileCode, color: 'text-green-400' },
    'env': { icon: FileCode, color: 'text-gray-500' },
    
    // Web files
    'html': { icon: FileCode, color: 'text-orange-500' },
    'css': { icon: FileCode, color: 'text-blue-500' },
    'scss': { icon: FileCode, color: 'text-pink-500' },
    'sass': { icon: FileCode, color: 'text-pink-500' },
    
    // Documentation
    'md': { icon: FileText, color: 'text-blue-400' },
    'txt': { icon: FileText, color: 'text-gray-500' },
    'pdf': { icon: FileText, color: 'text-red-500' },
    
    // Images
    'png': { icon: FileImage, color: 'text-green-500' },
    'jpg': { icon: FileImage, color: 'text-green-500' },
    'jpeg': { icon: FileImage, color: 'text-green-500' },
    'gif': { icon: FileImage, color: 'text-green-500' },
    'svg': { icon: FileImage, color: 'text-purple-500' },
    'webp': { icon: FileImage, color: 'text-green-500' },
    
    // Video
    'mp4': { icon: FileVideo, color: 'text-red-500' },
    'avi': { icon: FileVideo, color: 'text-red-500' },
    'mov': { icon: FileVideo, color: 'text-red-500' },
    
    // Archives
    'zip': { icon: FileArchive, color: 'text-yellow-600' },
    'tar': { icon: FileArchive, color: 'text-yellow-600' },
    'gz': { icon: FileArchive, color: 'text-yellow-600' },
    'rar': { icon: FileArchive, color: 'text-yellow-600' },
  }
  
  return iconMap[ext || ''] || { icon: File, color: 'text-gray-500' }
}

interface TreeNodeProps {
  node: FileTreeNode
  level: number
  expandedNodes: Set<string>
  onToggleExpand: (path: string) => void
  selectedFile?: string
  onFileSelect: (filePath: string, node: FileTreeNode) => void
  selectedFiles: string[]
  onFileToggle: (filePath: string) => void
  multiSelect: boolean
  searchTerm: string
  changedFiles?: Set<string>
}

function TreeNode({ 
  node, 
  level, 
  expandedNodes, 
  onToggleExpand, 
  selectedFile, 
  onFileSelect,
  selectedFiles,
  onFileToggle,
  multiSelect,
  searchTerm,
  changedFiles,
}: TreeNodeProps) {
  const term = searchTerm.trim().toLowerCase()
  const isExpanded = expandedNodes.has(node.path) || (!!term && node.type === 'directory')
  const isChanged = changedFiles?.has(node.path) ?? false
  const isSelected = selectedFile === node.path
  const isMultiSelected = selectedFiles.includes(node.path)
  const { icon: Icon, color } = getFileIcon(node.name, node.type === 'directory')
  
  if (term && !containsMatch(node, term)) return null

  const handleClick = () => {
    if (node.type === 'directory') {
      onToggleExpand(node.path)
    } else {
      if (multiSelect) {
        onFileToggle(node.path)
      } else {
        onFileSelect(node.path, node)
      }
    }
  }

  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
    >
      <div
        className={`flex items-center gap-1 py-1 px-2 hover:bg-muted/50 cursor-pointer rounded-sm ${
          isSelected ? 'bg-primary/10 border-l-2 border-primary' : ''
        } ${isMultiSelected ? 'bg-blue-50 dark:bg-blue-950' : ''}`}
        style={{ paddingLeft: `${level * 12 + 8}px` }}
        onClick={handleClick}
      >
        {/* Expand/Collapse Icon */}
        {node.type === 'directory' && (
          <Button
            variant="ghost"
            size="sm"
            className="h-4 w-4 p-0 hover:bg-transparent"
            onClick={(e) => {
              e.stopPropagation()
              onToggleExpand(node.path)
            }}
          >
            {isExpanded ? (
              <ChevronDown className="h-3 w-3" />
            ) : (
              <ChevronRight className="h-3 w-3" />
            )}
          </Button>
        )}
        
        {/* Checkbox for multi-select */}
        {multiSelect && node.type === 'file' && (
          <input
            type="checkbox"
            checked={isMultiSelected}
            onChange={() => onFileToggle(node.path)}
            onClick={(e) => e.stopPropagation()}
            className="h-3 w-3"
          />
        )}

        {/* File/Folder Icon */}
        <div className="flex items-center gap-2 flex-1 min-w-0">
          {node.type === 'directory' && isExpanded ? (
            <FolderOpen className={`h-4 w-4 ${color} flex-shrink-0`} />
          ) : (
            <Icon className={`h-4 w-4 ${color} flex-shrink-0`} />
          )}
          
          {/* File/Folder Name */}
          <span className="text-sm truncate flex-1">{node.name}</span>
          
          {/* File Count Badge for Directories */}
          {isChanged && (
            <span className="h-2 w-2 rounded-full bg-orange-500" title="Changed on disk since this snapshot" />
          )}

          {node.type === 'directory' && !!node.file_count && (
            <Badge variant="secondary" className="text-xs h-4 px-1">
              {node.file_count}
            </Badge>
          )}
        </div>
      </div>

      {/* Children */}
      <AnimatePresence>
        {node.type === 'directory' && isExpanded && node.children && (
          <motion.div
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: 'auto', opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={{ duration: 0.2 }}
          >
            {node.children.map((child) => (
                <TreeNode
                  key={child.path}
                  node={child}
                  level={level + 1}
                  expandedNodes={expandedNodes}
                  onToggleExpand={onToggleExpand}
                  selectedFile={selectedFile}
                  onFileSelect={onFileSelect}
                  selectedFiles={selectedFiles}
                  onFileToggle={onFileToggle}
                  multiSelect={multiSelect}
                  searchTerm={searchTerm}
                  changedFiles={changedFiles}
                />
              ))}
          </motion.div>
        )}
      </AnimatePresence>
    </motion.div>
  )
}

export function FileTree({ 
  snapshotId, 
  selectedFile, 
  onFileSelect, 
  selectedFiles, 
  onFileToggle, 
  multiSelect,
  changedFiles,
}: FileTreeProps) {
  const { data: fileTree, isPending, error } = useFileTree(snapshotId)
  const [expandedNodes, setExpandedNodes] = useState<Set<string>>(new Set(['/', '~']))
  const [searchTerm, setSearchTerm] = useState('')

  const handleToggleExpand = (path: string) => {
    const newExpanded = new Set(expandedNodes)
    if (newExpanded.has(path)) {
      newExpanded.delete(path)
    } else {
      newExpanded.add(path)
    }
    setExpandedNodes(newExpanded)
  }

  const clearSearch = () => {
    setSearchTerm('')
  }

  if (!snapshotId) {
    return <div className="p-4 text-center text-sm text-muted-foreground">No snapshot selected</div>
  }

  if (isPending) {
    return (
      <div className="p-4 space-y-2">
        <Skeleton className="h-8 w-full" />
        {Array.from({ length: 8 }).map((_, i) => (
          <div key={i} className="flex items-center gap-2" style={{ paddingLeft: `${(i % 3) * 12}px` }}>
            <Skeleton className="h-4 w-4" />
            <Skeleton className="h-4 flex-1" />
          </div>
        ))}
      </div>
    )
  }

  if (error || !fileTree) {
    return (
      <div className="p-4 text-center text-muted-foreground">
        <Folder className="h-12 w-12 mx-auto mb-4 opacity-50" />
        <p>Failed to load file tree</p>
        <p className="text-sm">{error?.message}</p>
      </div>
    )
  }

  return (
    <div className="h-full flex flex-col">
      {/* Search Bar */}
      <div className="p-3 border-b">
        <div className="relative">
          <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-muted-foreground" />
          <Input
            placeholder="Search files..."
            value={searchTerm}
            onChange={(e) => setSearchTerm(e.target.value)}
            className="pl-10 pr-8"
          />
          {searchTerm && (
            <Button
              variant="ghost"
              size="sm"
              className="absolute right-1 top-1/2 transform -translate-y-1/2 h-6 w-6 p-0"
              onClick={clearSearch}
            >
              <X className="h-3 w-3" />
            </Button>
          )}
        </div>
      </div>

      {/* File Tree */}
      <div className="flex-1 overflow-auto">
        <div className="p-2">
          {fileTree.map((node) => (
            <TreeNode
              key={node.path}
              node={node}
              level={0}
              expandedNodes={expandedNodes}
              onToggleExpand={handleToggleExpand}
              selectedFile={selectedFile}
              onFileSelect={onFileSelect}
              selectedFiles={selectedFiles}
              onFileToggle={onFileToggle}
              multiSelect={multiSelect}
              searchTerm={searchTerm}
              changedFiles={changedFiles}
            />
          ))}
        </div>
      </div>

      {/* Multi-select Summary */}
      {multiSelect && selectedFiles.length > 0 && (
        <div className="p-3 border-t bg-muted/50">
          <p className="text-sm text-muted-foreground">
            {selectedFiles.length} file{selectedFiles.length !== 1 ? 's' : ''} selected
          </p>
        </div>
      )}
    </div>
  )
}