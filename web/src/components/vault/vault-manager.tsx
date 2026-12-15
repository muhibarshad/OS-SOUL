'use client'

import { useMemo, useState } from 'react'
import { motion } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { toast } from 'sonner'
import {
  Cloud,
  Eye,
  EyeOff,
  FileKey,
  History,
  Key,
  Loader2,
  Lock,
  Plus,
  RotateCcw,
  Shield,
  Trash2,
  Unlock,
} from 'lucide-react'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from '@/components/ui/dialog'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import {
  useAddVaultSecret,
  useDeleteVaultSecret,
  useLockVault,
  useRestoreVaultSecret,
  useUnlockVault,
  useVaultAuditLog,
  useVaultSecrets,
  useVaultStatus,
} from '@/hooks/use-api'
import type { VaultSecret } from '@/types'

type Category = VaultSecret['category']

const CATEGORIES: Record<Category, { label: string; icon: typeof Key; placeholder: string }> = {
  ssh_key: { label: 'SSH keys', icon: Key, placeholder: '~/.ssh/id_ed25519' },
  gpg_key: { label: 'GPG keys', icon: FileKey, placeholder: '~/.gnupg/private-keys-v1.d/ABCD.key' },
  cloud_credential: { label: 'Cloud credentials', icon: Cloud, placeholder: '~/.aws/credentials' },
  custom: { label: 'Other files', icon: Shield, placeholder: '~/.config/gh/hosts.yml' },
}

function UnlockForm({ initialized }: { initialized: boolean }) {
  const unlock = useUnlockVault()
  const [passphrase, setPassphrase] = useState('')
  const [confirm, setConfirm] = useState('')
  const [show, setShow] = useState(false)
  const mismatch = !initialized && confirm.length > 0 && confirm !== passphrase

  const submit = (e: React.FormEvent) => {
    e.preventDefault()
    if (!passphrase || mismatch || (!initialized && confirm !== passphrase)) return
    unlock.mutate(passphrase, {
      onSuccess: () => {
        toast.success(initialized ? 'Vault unlocked' : 'Vault passphrase set and vault unlocked')
        setPassphrase('')
        setConfirm('')
      },
      onError: (err) => toast.error('Could not unlock the vault', { description: err.message }),
    })
  }

  return (
    <form onSubmit={submit} className="space-y-3">
      {!initialized && (
        <p className="rounded-md border border-blue-200 bg-blue-50 p-3 text-sm text-blue-900 dark:border-blue-900 dark:bg-blue-950/40 dark:text-blue-200">
          The vault is empty. The passphrase you enter now becomes the vault passphrase; you need it on every machine
          to decrypt your secrets, and it cannot be recovered.
        </p>
      )}
      <div className="space-y-2">
        <Label htmlFor="vault-passphrase">{initialized ? 'Passphrase' : 'New passphrase'}</Label>
        <div className="relative">
          <Input
            id="vault-passphrase"
            type={show ? 'text' : 'password'}
            value={passphrase}
            onChange={(e) => setPassphrase(e.target.value)}
            autoComplete={initialized ? 'current-password' : 'new-password'}
            className="pr-10"
          />
          <Button
            type="button"
            variant="ghost"
            size="sm"
            className="absolute right-0 top-0 h-full px-3"
            onClick={() => setShow(!show)}
            aria-label={show ? 'Hide passphrase' : 'Show passphrase'}
          >
            {show ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
          </Button>
        </div>
      </div>
      {!initialized && (
        <div className="space-y-2">
          <Label htmlFor="vault-confirm">Repeat passphrase</Label>
          <Input
            id="vault-confirm"
            type={show ? 'text' : 'password'}
            value={confirm}
            onChange={(e) => setConfirm(e.target.value)}
            autoComplete="new-password"
          />
          {mismatch && <p className="text-xs text-red-600">The passphrases do not match.</p>}
        </div>
      )}
      <Button type="submit" disabled={unlock.isPending || !passphrase || (!initialized && confirm !== passphrase)}>
        {unlock.isPending ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <Unlock className="mr-2 h-4 w-4" />}
        {initialized ? 'Unlock vault' : 'Set passphrase and unlock'}
      </Button>
    </form>
  )
}

function AddSecretDialog({ disabled }: { disabled: boolean }) {
  const add = useAddVaultSecret()
  const [open, setOpen] = useState(false)
  const [name, setName] = useState('')
  const [category, setCategory] = useState<Category>('ssh_key')
  const [filePath, setFilePath] = useState('')

  const submit = (e: React.FormEvent) => {
    e.preventDefault()
    add.mutate(
      { name: name.trim() || filePath.split('/').pop() || filePath, category, file_path: filePath.trim() },
      {
        onSuccess: (secret) => {
          toast.success(`Encrypted ${secret.name} into the vault`)
          setOpen(false)
          setName('')
          setFilePath('')
        },
        onError: (err) => toast.error('Could not add the secret', { description: err.message }),
      },
    )
  }

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button disabled={disabled} title={disabled ? 'Unlock the vault first' : undefined}>
          <Plus className="mr-2 h-4 w-4" />
          Add secret
        </Button>
      </DialogTrigger>
      <DialogContent>
        <form onSubmit={submit} className="space-y-4">
          <DialogHeader>
            <DialogTitle>Add a secret file</DialogTitle>
            <DialogDescription>
              The daemon reads the file from this machine and stores it encrypted in the vault. The original file is not
              changed.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-2">
            <Label>Category</Label>
            <Select value={category} onValueChange={(v) => setCategory(v as Category)}>
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {(Object.keys(CATEGORIES) as Category[]).map((c) => (
                  <SelectItem key={c} value={c}>
                    {CATEGORIES[c].label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <div className="space-y-2">
            <Label htmlFor="secret-path">File path</Label>
            <Input
              id="secret-path"
              value={filePath}
              onChange={(e) => setFilePath(e.target.value)}
              placeholder={CATEGORIES[category].placeholder}
              className="font-mono"
              spellCheck={false}
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="secret-name">Name (optional)</Label>
            <Input id="secret-name" value={name} onChange={(e) => setName(e.target.value)} placeholder="Work SSH key" />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => setOpen(false)}>
              Cancel
            </Button>
            <Button type="submit" disabled={add.isPending || !filePath.trim()}>
              {add.isPending && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
              Encrypt into vault
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  )
}

function SecretRow({ secret, locked }: { secret: VaultSecret; locked: boolean }) {
  const restore = useRestoreVaultSecret()
  const remove = useDeleteVaultSecret()
  const Icon = CATEGORIES[secret.category]?.icon ?? Shield

  const handleRestore = () =>
    restore.mutate(secret.id, {
      onSuccess: (res) => toast.success(`Restored ${secret.name}`, { description: `Written to ${res.path} (mode 600)` }),
      onError: (err) => toast.error('Restore failed', { description: err.message }),
    })

  const handleDelete = () =>
    remove.mutate(secret.id, {
      onSuccess: () => toast.success(`Removed ${secret.name} from the vault`),
      onError: (err) => toast.error('Delete failed', { description: err.message }),
    })

  return (
    <div className="flex items-center justify-between gap-3 rounded-lg border p-3">
      <div className="flex min-w-0 items-center gap-3">
        <Icon className="h-5 w-5 shrink-0 text-muted-foreground" />
        <div className="min-w-0">
          <p className="truncate font-medium">{secret.name}</p>
          <p className="truncate text-xs text-muted-foreground">
            {secret.metadata.file_path && <code className="font-mono">{secret.metadata.file_path}</code>}
            {secret.metadata.fingerprint && ` · ${secret.metadata.fingerprint}`}
            {` · updated ${formatDistanceToNow(new Date(secret.updated_at), { addSuffix: true })}`}
          </p>
        </div>
        {secret.metadata.status && secret.metadata.status !== 'active' && (
          <Badge variant="outline" className="border-amber-500 text-amber-600">
            {secret.metadata.status.replace('_', ' ')}
          </Badge>
        )}
      </div>
      <div className="flex shrink-0 gap-1">
        <Button
          variant="outline"
          size="sm"
          onClick={handleRestore}
          disabled={locked || restore.isPending}
          title={locked ? 'Unlock the vault to restore' : 'Write the decrypted file to this machine'}
        >
          {restore.isPending ? <Loader2 className="h-3 w-3 animate-spin" /> : <RotateCcw className="h-3 w-3" />}
          <span className="ml-1 hidden sm:inline">Restore</span>
        </Button>
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button variant="ghost" size="sm" disabled={remove.isPending} aria-label={`Delete ${secret.name}`}>
              <Trash2 className="h-4 w-4" />
            </Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Remove {secret.name} from the vault?</AlertDialogTitle>
              <AlertDialogDescription>
                The encrypted copy is deleted from the vault and stops syncing to other machines. The file on this
                machine is not touched.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction onClick={handleDelete} className="bg-destructive text-destructive-foreground hover:bg-destructive/90">
                Remove
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </div>
    </div>
  )
}

export function VaultManager() {
  const { data: status, isPending, error } = useVaultStatus()
  const { data: secrets, isPending: secretsPending } = useVaultSecrets(!!status)
  const { data: audit } = useVaultAuditLog(!!status)
  const lock = useLockVault()

  const grouped = useMemo(() => {
    const out: Partial<Record<Category, VaultSecret[]>> = {}
    for (const s of secrets ?? []) (out[s.category] ??= []).push(s)
    return out
  }, [secrets])

  if (isPending) {
    return (
      <div className="flex items-center justify-center py-12">
        <Loader2 className="h-8 w-8 animate-spin" />
      </div>
    )
  }

  if (error || !status) {
    return (
      <Card>
        <CardContent className="py-10 text-center text-muted-foreground">Could not load the vault: {error?.message}</CardContent>
      </Card>
    )
  }

  const locked = status.is_locked

  return (
    <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} className="space-y-6">
      <Card>
        <CardHeader>
          <div className="flex items-center justify-between gap-2">
            <CardTitle className="flex items-center gap-2">
              {locked ? <Lock className="h-5 w-5" /> : <Unlock className="h-5 w-5 text-green-600" />}
              Vault is {locked ? 'locked' : 'unlocked'}
            </CardTitle>
            {!locked && (
              <Button
                variant="outline"
                onClick={() =>
                  lock.mutate(undefined, {
                    onSuccess: () => toast.success('Vault locked'),
                    onError: (err) => toast.error('Could not lock the vault', { description: err.message }),
                  })
                }
                disabled={lock.isPending}
              >
                <Lock className="mr-2 h-4 w-4" />
                Lock now
              </Button>
            )}
          </div>
          <CardDescription>
            {status.encryption_method}
            {status.auto_lock_after_minutes > 0 && ` · auto-locks after ${status.auto_lock_after_minutes} min`}
            {status.last_backup && ` · last backup ${formatDistanceToNow(new Date(status.last_backup), { addSuffix: true })}`}
          </CardDescription>
        </CardHeader>
        {locked && (
          <CardContent>
            <UnlockForm initialized={status.initialized} />
          </CardContent>
        )}
      </Card>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <div>
            <CardTitle>Secrets</CardTitle>
            <CardDescription>Encrypted files that travel with your snapshots</CardDescription>
          </div>
          <AddSecretDialog disabled={locked} />
        </CardHeader>
        <CardContent className="space-y-6">
          {secretsPending ? (
            <div className="flex justify-center py-6">
              <Loader2 className="h-6 w-6 animate-spin" />
            </div>
          ) : !secrets?.length ? (
            <p className="py-6 text-center text-sm text-muted-foreground">
              No secrets yet. {locked ? 'Unlock the vault, then add' : 'Add'} a file such as{' '}
              <code className="font-mono">~/.ssh/id_ed25519</code>.
            </p>
          ) : (
            (Object.keys(CATEGORIES) as Category[])
              .filter((c) => grouped[c]?.length)
              .map((c) => (
                <div key={c} className="space-y-2">
                  <h3 className="text-sm font-medium text-muted-foreground">
                    {CATEGORIES[c].label} ({grouped[c]!.length})
                  </h3>
                  {grouped[c]!.map((s) => (
                    <SecretRow key={s.id} secret={s} locked={locked} />
                  ))}
                </div>
              ))
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <History className="h-5 w-5" />
            Audit log
          </CardTitle>
        </CardHeader>
        <CardContent>
          {!audit?.length ? (
            <p className="text-sm text-muted-foreground">No vault activity yet.</p>
          ) : (
            <ScrollArea className="h-64">
              <div className="divide-y pr-3">
                {audit.map((entry) => (
                  <div key={entry.id} className="flex items-center justify-between py-2 text-sm">
                    <span>
                      <Badge variant="outline" className="mr-2">
                        {entry.action}
                      </Badge>
                      {entry.secret_name ?? 'vault'}
                    </span>
                    <span className="text-xs text-muted-foreground">
                      {entry.user} · {formatDistanceToNow(new Date(entry.timestamp), { addSuffix: true })}
                    </span>
                  </div>
                ))}
              </div>
            </ScrollArea>
          )}
        </CardContent>
      </Card>
    </motion.div>
  )
}
