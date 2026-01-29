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
import { udsClient } from '@/lib/api'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { Plus } from 'lucide-react'

export function CreateSnapshotDialog() {
  const [open, setOpen] = useState(false)
  const [message, setMessage] = useState('')
  const queryClient = useQueryClient()

  const createSnapshotMutation = useMutation({
    mutationFn: (message?: string) => udsClient.createSnapshot(message),
    onSuccess: (snapshot) => {
      toast.success('Snapshot created successfully', {
        description: `Snapshot ${snapshot.id.slice(0, 8)} is being processed`,
      })
      queryClient.invalidateQueries({ queryKey: ['snapshots'] })
      setOpen(false)
      setMessage('')
    },
    onError: (error) => {
      toast.error('Failed to create snapshot', {
        description: error.message,
      })
    },
  })

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    createSnapshotMutation.mutate(message || undefined)
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          Create Snapshot
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-[425px]">
        <form onSubmit={handleSubmit}>
          <DialogHeader>
            <DialogTitle>Create New Snapshot</DialogTitle>
            <DialogDescription>
              Capture the current state of your development environment.
            </DialogDescription>
          </DialogHeader>
          <div className="grid gap-4 py-4">
            <div className="grid gap-2">
              <Label htmlFor="message">Message (optional)</Label>
              <Textarea
                id="message"
                placeholder="Describe what this snapshot captures..."
                value={message}
                onChange={(e) => setMessage(e.target.value)}
                rows={3}
              />
            </div>
          </div>
          <DialogFooter>
            <Button
              type="button"
              variant="outline"
              onClick={() => setOpen(false)}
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