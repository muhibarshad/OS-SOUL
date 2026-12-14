'use client'

import { useEffect, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Checkbox } from '@/components/ui/checkbox'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from '@/components/ui/dialog'
import { CopyButton } from '@/components/shared/copy-button'
import { useRestore } from '@/hooks/use-api'
import { useConnectionMode } from '@/lib/connection'
import { AlertTriangle, CheckCircle, FilePlus, FileText, Loader2, Package, RefreshCw, RotateCcw, Terminal } from 'lucide-react'
import { toast } from 'sonner'
import { RESULT_TOAST } from '@/lib/websocket'
import type { RestorePlan } from '@/types'

function formatSize(bytes: number) {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`
}

const ACTION_STYLE: Record<RestorePlan['files'][number]['action'], string> = {
  create: 'border-green-500 text-green-600',
  update: 'border-amber-500 text-amber-600',
  unchanged: 'text-muted-foreground',
}

interface RestorePanelProps {
  snapshotId: string
  snapshotLabel?: string
  /** Start the dry run immediately (default true). */
  autoPlan?: boolean
  onDone?: (plan: RestorePlan) => void
}

/**
 * Two-step restore: POST /restore with dry_run=true to show the plan, then the
 * same request with dry_run=false. Files are written by the daemon (with
 * backups); missing packages are installed by the user running the script.
 */
export function RestorePanel({ snapshotId, snapshotLabel, autoPlan = true, onDone }: RestorePanelProps) {
  const mode = useConnectionMode()
  const [restoreFiles, setRestoreFiles] = useState(true)
  const [restorePackages, setRestorePackages] = useState(true)
  const [createBackups, setCreateBackups] = useState(true)
  const [plan, setPlan] = useState<RestorePlan | null>(null)
  const [result, setResult] = useState<RestorePlan | null>(null)
  const dryRun = useRestore()
  const apply = useRestore()

  const runPlan = () => {
    setResult(null)
    dryRun.mutate(
      {
        snapshot_id: snapshotId,
        restore_files: restoreFiles,
        restore_packages: restorePackages,
        create_backups: createBackups,
        dry_run: true,
      },
      {
        onSuccess: setPlan,
        onError: (e) => toast.error('Could not build the restore plan', { description: e.message }),
      },
    )
  }

  useEffect(() => {
    if (autoPlan) runPlan()
    // re-plan when the snapshot or options change
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [snapshotId, restoreFiles, restorePackages, autoPlan])

  const confirm = () => {
    apply.mutate(
      {
        snapshot_id: snapshotId,
        restore_files: restoreFiles,
        restore_packages: restorePackages,
        create_backups: createBackups,
        dry_run: false,
      },
      {
        onSuccess: (done) => {
          setResult(done)
          onDone?.(done)
          toast.success('Restore completed', {
            id: RESULT_TOAST.restore,
            description: done.backup_dir ? `Backups saved in ${done.backup_dir}` : undefined,
          })
        },
        onError: (e) => toast.error('Restore failed', { id: RESULT_TOAST.restore, description: e.message }),
      },
    )
  }

  const files = plan?.files ?? []
  const toCreate = files.filter((f) => f.action === 'create')
  const toUpdate = files.filter((f) => f.action === 'update')
  const unchanged = files.filter((f) => f.action === 'unchanged')
  const changes = toCreate.length + toUpdate.length
  const shown = result ?? plan

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-4 rounded-lg bg-muted/50 p-3 text-sm">
        <label className="flex items-center gap-2">
          <Checkbox checked={restoreFiles} onCheckedChange={(v) => setRestoreFiles(v === true)} disabled={!!result} />
          Dotfiles &amp; settings
        </label>
        <label className="flex items-center gap-2">
          <Checkbox checked={restorePackages} onCheckedChange={(v) => setRestorePackages(v === true)} disabled={!!result} />
          Packages
        </label>
        <label className="flex items-center gap-2">
          <Checkbox checked={createBackups} onCheckedChange={(v) => setCreateBackups(v === true)} disabled={!!result} />
          Back up files before overwriting
        </label>
        <div className="flex-1" />
        <Button variant="ghost" size="sm" onClick={runPlan} disabled={dryRun.isPending || !!result}>
          <RefreshCw className={`mr-1 h-3 w-3 ${dryRun.isPending ? 'animate-spin' : ''}`} />
          Re-check
        </Button>
      </div>

      {dryRun.isPending && !plan && (
        <div className="flex items-center justify-center gap-2 py-10 text-sm text-muted-foreground">
          <Loader2 className="h-4 w-4 animate-spin" /> Comparing {snapshotLabel ?? 'the snapshot'} with this machine...
        </div>
      )}

      {dryRun.isError && !plan && (
        <div className="rounded-lg border border-red-200 bg-red-50 p-3 text-sm text-red-700 dark:border-red-900 dark:bg-red-950/40 dark:text-red-300">
          {dryRun.error.message}
        </div>
      )}

      {shown && (
        <>
          {result && (
            <div className="flex items-start gap-2 rounded-lg border border-green-200 bg-green-50 p-3 text-sm text-green-800 dark:border-green-900 dark:bg-green-950/40 dark:text-green-300">
              <CheckCircle className="mt-0.5 h-4 w-4 shrink-0" />
              <div>
                <p className="font-medium">
                  Restore {result.status === 'completed' ? 'completed' : result.status}: {changes} file(s) written.
                </p>
                {result.backup_dir && (
                  <p>
                    Previous versions were backed up to <code className="font-mono">{result.backup_dir}</code>.
                  </p>
                )}
                {result.packages.length > 0 && <p>Install the missing packages with the script below.</p>}
                {mode === 'demo' && <p className="text-xs opacity-80">Demo mode: nothing was written to your machine.</p>}
              </div>
            </div>
          )}

          <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
            <Stat label="Create" value={toCreate.length} className="text-green-600" />
            <Stat label="Update" value={toUpdate.length} className="text-amber-600" />
            <Stat label="Unchanged" value={unchanged.length} className="text-muted-foreground" />
            <Stat label="Missing packages" value={shown.packages.length} className="text-blue-600" />
          </div>

          {restoreFiles && files.length > 0 && (
            <div>
              <h4 className="mb-2 flex items-center gap-2 text-sm font-medium">
                <FileText className="h-4 w-4" /> Files
              </h4>
              <ScrollArea className="h-48 rounded-md border">
                <ul className="divide-y text-sm">
                  {[...toCreate, ...toUpdate, ...unchanged].map((f) => (
                    <li key={f.path} className="flex items-center justify-between gap-2 px-3 py-1.5">
                      <span className="flex min-w-0 items-center gap-2">
                        {f.action === 'create' ? (
                          <FilePlus className="h-3 w-3 shrink-0 text-green-600" />
                        ) : (
                          <FileText className="h-3 w-3 shrink-0 text-muted-foreground" />
                        )}
                        <code className="truncate font-mono text-xs">{f.path}</code>
                      </span>
                      <span className="flex shrink-0 items-center gap-2">
                        <span className="text-xs text-muted-foreground">{formatSize(f.size)}</span>
                        <Badge variant="outline" className={`text-xs ${ACTION_STYLE[f.action]}`}>
                          {f.action}
                        </Badge>
                      </span>
                    </li>
                  ))}
                </ul>
              </ScrollArea>
            </div>
          )}

          {restorePackages && (
            <div className="space-y-2">
              <h4 className="flex items-center gap-2 text-sm font-medium">
                <Package className="h-4 w-4" /> Packages missing on this machine ({shown.packages.length})
              </h4>
              {shown.packages.length === 0 ? (
                <p className="text-sm text-muted-foreground">Every package from this snapshot is already installed.</p>
              ) : (
                <>
                  <div className="flex flex-wrap gap-1">
                    {shown.packages.slice(0, 40).map((p) => (
                      <Badge key={`${p.manager}:${p.name}`} variant="secondary" className="font-mono text-xs">
                        {p.manager}:{p.name}@{p.version}
                      </Badge>
                    ))}
                    {shown.packages.length > 40 && (
                      <Badge variant="outline">+{shown.packages.length - 40} more</Badge>
                    )}
                  </div>
                  <div className="rounded-md border">
                    <div className="flex items-center justify-between border-b px-3 py-2">
                      <span className="flex items-center gap-2 text-xs font-medium">
                        <Terminal className="h-3 w-3" /> Install script (run it yourself)
                      </span>
                      <CopyButton text={shown.script} label="Copy script" />
                    </div>
                    <pre className="max-h-56 overflow-auto bg-muted/40 p-3 font-mono text-xs leading-relaxed">{shown.script}</pre>
                  </div>
                  <p className="text-xs text-muted-foreground">
                    The dashboard never installs packages. Run the script above, or on the machine run{' '}
                    <code className="rounded bg-muted px-1 font-mono">uds restore {snapshotId} --install</code>.
                  </p>
                </>
              )}
            </div>
          )}

          {!result && (
            <div className="flex items-center justify-between gap-3 border-t pt-4">
              <p className="flex items-center gap-2 text-xs text-muted-foreground">
                <AlertTriangle className="h-3 w-3 text-amber-500" />
                {changes > 0
                  ? `${changes} file(s) on this machine will be overwritten${createBackups ? ' (backed up first)' : ''}.`
                  : 'No files need to change.'}
              </p>
              <Button onClick={confirm} disabled={apply.isPending || dryRun.isPending || (changes === 0 && !restorePackages)}>
                {apply.isPending ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <RotateCcw className="mr-2 h-4 w-4" />}
                {changes > 0 ? `Restore ${changes} file(s)` : 'Mark restored'}
              </Button>
            </div>
          )}
        </>
      )}
    </div>
  )
}

function Stat({ label, value, className }: { label: string; value: number; className?: string }) {
  return (
    <div className="rounded-lg border p-3 text-center">
      <p className={`text-2xl font-bold ${className ?? ''}`}>{value}</p>
      <p className="text-xs text-muted-foreground">{label}</p>
    </div>
  )
}

interface RestoreDialogProps {
  snapshotId: string
  snapshotLabel?: string
  trigger?: React.ReactNode
  open?: boolean
  onOpenChange?: (open: boolean) => void
}

export function RestoreDialog({ snapshotId, snapshotLabel, trigger, open, onOpenChange }: RestoreDialogProps) {
  const [internalOpen, setInternalOpen] = useState(false)
  const isOpen = open ?? internalOpen
  const setOpen = onOpenChange ?? setInternalOpen
  return (
    <Dialog open={isOpen} onOpenChange={setOpen}>
      {trigger && <DialogTrigger asChild>{trigger}</DialogTrigger>}
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <RotateCcw className="h-5 w-5" /> Restore {snapshotLabel ?? snapshotId}
          </DialogTitle>
          <DialogDescription>
            Review what would change on this machine before anything is written.
          </DialogDescription>
        </DialogHeader>
        {isOpen && <RestorePanel snapshotId={snapshotId} snapshotLabel={snapshotLabel} />}
      </DialogContent>
    </Dialog>
  )
}
