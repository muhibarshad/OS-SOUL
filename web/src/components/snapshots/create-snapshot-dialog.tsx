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
import { useCreateSnapshot } from '@/hooks/use-api'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import { RESULT_TOAST } from '@/lib/websocket'
import { toast } from 'sonner'
import { Plus, Camera } from 'lucide-react'

interface CreateSnapshotDialogProps {
  trigger?: React.ReactNode
}

export function CreateSnapshotDialog({ trigger }: CreateSnapshotDialogProps) {
  const [open, setOpen] = useState(false)
  const [message, setMessage] = useState('')
  const [tags, setTags] = useState('')
  const createSnapshotMutation = useCreateSnapshot()
  const { operation } = useWebSocketContext()
  const live = operation?.kind === 'snapshot' ? operation : null

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    const tagArray = tags.split(',').map(tag => tag.trim()).filter(Boolean)
    createSnapshotMutation.mutate(
      { message: message.trim() || undefined, tags: tagArray.length > 0 ? tagArray : undefined },
      {
        onSuccess: (snapshot) => {
          // Same toast id as the websocket's snapshot_completed toast, so it shows once.
          toast.success('Snapshot completed', {
            id: RESULT_TOAST.snapshot,
            description: `${snapshot.message || snapshot.id.slice(0, 8)}: ${snapshot.package_count} packages, ${snapshot.file_count} files`,
          })
          setOpen(false)
          setMessage('')
          setTags('')
        },
        onError: (error) => toast.error('Snapshot failed', { id: RESULT_TOAST.snapshot, description: error.message }),
      },
    )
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
                  <span>{live?.stage || 'Capturing your environment...'}</span>
                  {live && <span>{Math.round(live.progress)}%</span>}
                </div>
                <Progress value={live ? live.progress : undefined} className={`h-2 ${live ? '' : 'animate-pulse'}`} />
                <p className="text-xs text-muted-foreground">
                  The daemon scans packages, dotfiles and settings; this can take a minute.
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