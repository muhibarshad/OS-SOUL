"use client"
'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { LoadingSpinner } from '@/components/shared/loading-spinner'
import { useSnapshots } from '@/hooks/use-api'
import { useState } from 'react'
import { Folder, File, ArrowLeft } from 'lucide-react'

export function FileBrowser() {
  const [selectedSnapshot, setSelectedSnapshot] = useState<string>('')
  const [currentPath, setCurrentPath] = useState<string>('/')
  const { data: snapshots, isLoading } = useSnapshots()

  if (isLoading) {
    return (
      <div className="flex items-center justify-center py-12">
        <LoadingSpinner size="lg" />
      </div>
    )
  }

  return (
    <div className="space-y-6">
      <div className="flex gap-4">
        <Select value={selectedSnapshot} onValueChange={setSelectedSnapshot}>
          <SelectTrigger className="w-64">
            <SelectValue placeholder="Select a snapshot" />
          </SelectTrigger>
          <SelectContent>
            {snapshots?.map(snapshot => (
              <SelectItem key={snapshot.id} value={snapshot.id}>
                {snapshot.message || `Snapshot ${snapshot.id.slice(0, 8)}`}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        
        {currentPath !== '/' && (
          <Button
            variant="outline"
            onClick={() => setCurrentPath('/')}
          >
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Root
          </Button>
        )}
      </div>

      {selectedSnapshot ? (
        <Card>
          <CardHeader>
            <CardTitle>Files in {currentPath}</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-center text-muted-foreground py-8">
              <Folder className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p>File browser implementation coming soon</p>
              <p className="text-sm">This will show files from the selected snapshot</p>
            </div>
          </CardContent>
        </Card>
      ) : (
        <Card>
          <CardContent className="pt-6">
            <div className="text-center text-muted-foreground">
              <File className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p>Select a snapshot to browse files</p>
            </div>
          </CardContent>
        </Card>
      )}
    </div>
  )
}