'use client'

import { useEffect, useState } from 'react'
import { toast } from 'sonner'
import { Eye, EyeOff, Loader2, Plug, PlugZap, TestTube, Unplug } from 'lucide-react'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import {
  DEFAULT_DAEMON_URL,
  clearConnection,
  probeDaemon,
  refreshConnection,
  setConnection,
  useConnection,
  type ConnectionMode,
} from '@/lib/connection'

const MODE_LABEL: Record<ConnectionMode, string> = {
  connected: 'Connected',
  demo: 'Demo mode',
  unauthorized: 'Token needed',
  checking: 'Checking...',
}

/** Where the dashboard finds the local `uds daemon`, and the token it uses. */
export function DaemonConnectionCard() {
  const conn = useConnection()
  const [url, setUrl] = useState(conn.url)
  const [token, setToken] = useState(conn.token)
  const [showToken, setShowToken] = useState(false)
  const [testing, setTesting] = useState(false)
  const [saving, setSaving] = useState(false)

  // Follow external changes (e.g. a #connect= link or Disconnect).
  useEffect(() => {
    setUrl(conn.url)
    setToken(conn.token)
  }, [conn.url, conn.token])

  const handleTest = async () => {
    setTesting(true)
    try {
      const result = await probeDaemon({ url: url || DEFAULT_DAEMON_URL, token })
      if (result.mode === 'connected') {
        toast.success('Daemon reachable and token accepted', {
          description: result.health ? `uds ${result.health.version}` : undefined,
        })
      } else if (result.mode === 'unauthorized') {
        toast.warning('Daemon reachable, but the token was not accepted', { description: 'Run `uds token` to print it.' })
      } else {
        toast.error('No daemon reachable', { description: result.error ?? undefined })
      }
    } finally {
      setTesting(false)
    }
  }

  const handleSave = async () => {
    setSaving(true)
    try {
      setConnection({ url: url || DEFAULT_DAEMON_URL, token })
      const next = await refreshConnection()
      if (next.mode === 'connected') toast.success('Connected to your daemon')
      else if (next.mode === 'unauthorized') toast.warning('Daemon reachable, but the token was not accepted')
      else toast.error('No daemon reachable; staying in demo mode', { description: next.error ?? undefined })
    } finally {
      setSaving(false)
    }
  }

  const handleDisconnect = () => {
    clearConnection()
    toast.info('Disconnected. Showing demo data.')
  }

  return (
    <Card>
      <CardHeader>
        <div className="flex items-center justify-between gap-2">
          <CardTitle className="flex items-center gap-2">
            <Plug className="h-5 w-5" />
            Daemon connection
          </CardTitle>
          <Badge variant={conn.mode === 'connected' ? 'default' : conn.mode === 'unauthorized' ? 'destructive' : 'secondary'}>
            {MODE_LABEL[conn.mode]}
          </Badge>
        </div>
        <CardDescription>
          The dashboard talks to <code className="font-mono">uds daemon</code> on your machine. Run{' '}
          <code className="font-mono">uds connect</code> to open the dashboard already connected, or paste the values here.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <div className="grid gap-4 md:grid-cols-2">
          <div className="space-y-2">
            <Label htmlFor="daemon-url">Daemon URL</Label>
            <Input
              id="daemon-url"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              placeholder={DEFAULT_DAEMON_URL}
              autoComplete="off"
              spellCheck={false}
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="daemon-token">Token</Label>
            <div className="relative">
              <Input
                id="daemon-token"
                type={showToken ? 'text' : 'password'}
                value={token}
                onChange={(e) => setToken(e.target.value)}
                placeholder="Output of `uds token`"
                autoComplete="off"
                spellCheck={false}
                className="pr-10"
              />
              <Button
                type="button"
                variant="ghost"
                size="sm"
                className="absolute right-0 top-0 h-full px-3"
                onClick={() => setShowToken(!showToken)}
                aria-label={showToken ? 'Hide token' : 'Show token'}
              >
                {showToken ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
              </Button>
            </div>
          </div>
        </div>

        {conn.error && conn.mode !== 'connected' && <p className="text-sm text-muted-foreground">{conn.error}</p>}
        {conn.mode === 'connected' && conn.health && (
          <p className="text-sm text-muted-foreground">
            uds {conn.health.version} on {conn.health.hostname}
          </p>
        )}

        <div className="flex flex-wrap gap-2">
          <Button variant="outline" onClick={handleTest} disabled={testing}>
            {testing ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <TestTube className="mr-2 h-4 w-4" />}
            Test
          </Button>
          <Button onClick={handleSave} disabled={saving || !token.trim()}>
            {saving ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <PlugZap className="mr-2 h-4 w-4" />}
            Save &amp; connect
          </Button>
          <Button variant="ghost" onClick={handleDisconnect} disabled={!conn.token && conn.mode === 'demo'}>
            <Unplug className="mr-2 h-4 w-4" />
            Disconnect
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}
