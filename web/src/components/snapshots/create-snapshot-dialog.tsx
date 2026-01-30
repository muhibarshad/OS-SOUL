"use client"
"use client"
'use client'

import { useState } from 'react'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Textarea } from '@/components/ui/textarea'
import { Progress } from '@/components/ui/progress'
import { udsClient } from '@/lib/api'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { Plus, Camera } from 'lucide-react'

interface CreateSnapshotDialogProps {
  trigger?: React.ReactNode
}

export function CreateSnapshotDialog({ trigger }: CreateSnapshotDialogProps) {
  const [open, setOpen] = useState(false)
  const [message, setMessage] = useState('')
  const [tags, setTags] = useState('')
  const [progress, setProgress] = useState(0)
  const queryClient = useQueryClient()

  const createSnapshotMutation = useMutation({
    mutationFn: async ({ message, tags }: { message?: string; tags?: string[] }) => {
      // Simulate progress updates
      setProgress(10)
      await new Promise(resolve => setTimeout(resolve, 500))
      setProgress(30)
      await new Promise(resolve => setTimeout(resolve, 500))
      setProgress(60)
      await new Promise(resolve => setTimeout(resolve, 500))
      setProgress(90)
      
      const result = await udsClient.createSnapshot(message, tags)
      setProgress(100)
      return result
    },
    onSuccess: (snapshot) => {
      toast.success('Snapshot created successfully', {
        description: `Snapshot ${snapshot.id.slice(0, 8)} is being processed`,
      })
      queryClient.invalidateQueries({ queryKey: ['snapshots'] })
      queryClient.invalidateQueries({ queryKey: ['status'] })
      queryClient.invalidateQueries({ queryKey: ['activity'] })
      setOpen(false)
      setMessage('')
      setTags('')
      setProgress(0)
    },
    onError: (error) => {
      toast.error('Failed to create snapshot', {
        description: error.message,
      })
      setProgress(0)
    },
  })

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    const tagArray = tags.split(',').map(tag => tag.trim()).filter(Boolean)
    createSnapshotMutation.mutate({ 
      message: message || undefined, 
      tags: tagArray.length > 0 ? tagArray : undefined 
    })
  }

  const defaultTrigger = (
    <Button>
      <Plus className="h-4 w-4 mr-2" />
      New Snapshot
    </Button>
  )

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        {trigger || defaultTrigger}
      </DialogTrigger>
      <DialogContent className="sm:max-w-[500px]">
        <form onSubmit={handleSubmit}>
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <Camera className="h-5 w-5" />
              Create New Snapshot
            </DialogTitle>
            <DialogDescription>
              Capture the current state of your development environment.
            </DialogDescription>
          </DialogHeader>
          
          <div className="grid gap-6 py-4">
            <div className="grid gap-2">
              <Label htmlFor="message">Message (optional)</Label>
              <Textarea
                id="message"
                placeholder="Describe what this snapshot captures..."
                value={message}
                onChange={(e) => setMessage(e.target.value)}
                rows={3}
                disabled={createSnapshotMutation.isPending}
              />
            </div>
            
            <div className="grid gap-2">
              <Label htmlFor="tags">Tags (optional)</Label>
              <Input
                id="tags"
                placeholder="backup, stable, pre-deploy (comma-separated)"
                value={tags}
                onChange={(e) => setTags(e.target.value)}
                disabled={createSnapshotMutation.isPending}
              />
              <p className="text-xs text-muted-foreground">
                Separate multiple tags with commas
              </p>
            </div>

            {createSnapshotMutation.isPending && (
              <div className="space-y-2">
                <div className="flex items-center justify-between text-sm">
                  <span>Creating snapshot...</span>
                  <span>{progress}%</span>
                </div>
                <Progress value={progress} className="h-2" />
                <p className="text-xs text-muted-foreground">
                  {progress < 30 && "Scanning files..."}
                  {progress >= 30 && progress < 60 && "Capturing packages..."}
                  {progress >= 60 && progress < 90 && "Processing data..."}
                  {progress >= 90 && "Finalizing snapshot..."}
                </p>
              </div>
            )}
          </div>
          
          <DialogFooter>
            <Button
              type="button"
              variant="outline"
              onClick={() => setOpen(false)}
              disabled={createSnapshotMutation.isPending}
            >
              Cancel
            </Button>
            <Button
              type="submit"
              disabled={createSnapshotMutation.isPending}
            >
              {createSnapshotMutation.isPending ? 'Creating...' : 'Create Snapshot'}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  )
}