'use client'

import Link from 'next/link'
import { Monitor } from 'lucide-react'
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { Button } from '@/components/ui/button'
import { CopyButton } from '@/components/shared/copy-button'
import { useSettings } from '@/hooks/use-api'

interface AddMachineDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
}

function Step({ n, title, children }: { n: number; title: string; children: React.ReactNode }) {
  return (
    <li className="flex gap-3">
      <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-primary text-xs font-semibold text-primary-foreground">
        {n}
      </span>
      <div className="min-w-0 flex-1 space-y-2">
        <p className="font-medium">{title}</p>
        {children}
      </div>
    </li>
  )
}

function Command({ text }: { text: string }) {
  return (
    <div className="flex items-center gap-2 rounded-md border bg-muted/40 px-3 py-2">
      <code className="flex-1 truncate font-mono text-xs">{text}</code>
      <CopyButton text={text} label="Copy" />
    </div>
  )
}

/**
 * Machines are not "added" from the dashboard: every machine that pushes to the
 * same git remote shows up here after a sync. This dialog explains how.
 */
export function AddMachineDialog({ open, onOpenChange }: AddMachineDialogProps) {
  const { data: settings } = useSettings()
  const remote = settings?.sync.git_remote_url

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Monitor className="h-5 w-5" />
            Add another machine
          </DialogTitle>
          <DialogDescription>
            Machines share snapshots through your git remote. Set the other machine up like this and it appears here
            after its first sync.
          </DialogDescription>
        </DialogHeader>

        <ol className="space-y-5 text-sm">
          <Step n={1} title="Install uds on the other machine">
            <p className="text-muted-foreground">
              Install the <code className="font-mono">uds</code> CLI and daemon there, then start the daemon:
            </p>
            <Command text="uds daemon" />
          </Step>

          <Step n={2} title="Use the same git remote">
            <p className="text-muted-foreground">
              Open that machine&apos;s dashboard (run <code className="font-mono">uds connect</code> there), go to Settings and
              set the git remote to:
            </p>
            {remote ? (
              <Command text={remote} />
            ) : (
              <p className="rounded-md border border-dashed p-2 text-xs text-muted-foreground">
                No git remote is set on this machine yet.{' '}
                <Link href="/settings" className="underline" onClick={() => onOpenChange(false)}>
                  Set one in Settings
                </Link>{' '}
                first.
              </p>
            )}
          </Step>

          <Step n={3} title="Sync">
            <p className="text-muted-foreground">On the other machine, push its first snapshot:</p>
            <Command text="uds sync" />
            <p className="text-muted-foreground">Then sync here as well, and the new machine appears in this list.</p>
          </Step>
        </ol>

        <div className="flex justify-end">
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Done
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  )
}
