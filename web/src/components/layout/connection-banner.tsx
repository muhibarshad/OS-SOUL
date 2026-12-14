'use client'

import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { refreshConnection, setConnection, useConnection } from '@/lib/connection'
import { FlaskConical, KeyRound, Loader2 } from 'lucide-react'
import { toast } from 'sonner'

/** Top-of-page banner explaining demo mode or asking for the daemon token. */
export function ConnectionBanner() {
  const { mode, url, error } = useConnection()
  const [token, setToken] = useState('')
  const [saving, setSaving] = useState(false)

  if (mode === 'demo') {
    return (
      <div
        role="status"
        className="flex items-start gap-3 border-b border-amber-200 bg-amber-50 px-6 py-3 text-sm text-amber-900 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-200"
      >
        <FlaskConical className="mt-0.5 h-4 w-4 shrink-0" />
        <p>
          <span className="font-semibold">Demo mode:</span> showing sample data. Run{' '}
          <code className="rounded bg-amber-100 px-1 py-0.5 font-mono text-xs dark:bg-amber-900/60">uds daemon</code> then{' '}
          <code className="rounded bg-amber-100 px-1 py-0.5 font-mono text-xs dark:bg-amber-900/60">uds connect</code> on
          your machine to manage your real environment.
        </p>
      </div>
    )
  }

  if (mode === 'unauthorized') {
    const save = async (e: React.FormEvent) => {
      e.preventDefault()
      if (!token.trim()) return
      setSaving(true)
      setConnection({ token: token.trim() })
      const s = await refreshConnection()
      setSaving(false)
      if (s.mode === 'connected') {
        toast.success('Connected to your uds daemon')
        setToken('')
      } else if (s.mode === 'unauthorized') {
        toast.error('The daemon rejected that token')
      }
    }
    return (
      <div className="border-b border-red-200 bg-red-50 px-6 py-3 text-sm text-red-900 dark:border-red-900 dark:bg-red-950/40 dark:text-red-200">
        <form onSubmit={save} className="flex flex-wrap items-center gap-3">
          <KeyRound className="h-4 w-4 shrink-0" />
          <p className="flex-1 min-w-[16rem]">
            <span className="font-semibold">Token needed.</span> The daemon at <code className="font-mono text-xs">{url}</code>{' '}
            is running but {error === 'No token set' ? 'no token is set' : 'did not accept the token'}. Run{' '}
            <code className="rounded bg-red-100 px-1 py-0.5 font-mono text-xs dark:bg-red-900/60">uds token</code> and paste it here.
          </p>
          <Input
            type="password"
            value={token}
            onChange={(e) => setToken(e.target.value)}
            placeholder="Daemon token"
            aria-label="Daemon token"
            className="h-8 w-64 bg-background"
            autoComplete="off"
          />
          <Button type="submit" size="sm" disabled={saving || !token.trim()}>
            {saving && <Loader2 className="mr-2 h-3 w-3 animate-spin" />}
            Connect
          </Button>
        </form>
      </div>
    )
  }

  return null
}
