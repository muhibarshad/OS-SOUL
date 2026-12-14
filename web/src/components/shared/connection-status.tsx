'use client'

import { Button } from '@/components/ui/button'
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip'
import { useConnectionStatus, type LiveStatus } from '@/components/providers/websocket-provider'
import { useConnection } from '@/lib/connection'
import { AlertCircle, FlaskConical, KeyRound, Loader2, Wifi, WifiOff } from 'lucide-react'

const LABELS: Record<LiveStatus, string> = {
  connected: 'Live',
  connecting: 'Connecting...',
  reconnecting: 'Reconnecting...',
  disconnected: 'Offline',
  demo: 'Demo',
  unauthorized: 'Token needed',
  checking: 'Checking...',
}

const DOTS: Record<LiveStatus, string> = {
  connected: 'bg-green-500',
  connecting: 'bg-yellow-500',
  reconnecting: 'bg-yellow-500',
  disconnected: 'bg-red-500',
  demo: 'bg-amber-500',
  unauthorized: 'bg-red-500',
  checking: 'bg-gray-400',
}

function StatusIcon({ status }: { status: LiveStatus }) {
  switch (status) {
    case 'connected':
      return <Wifi className="h-3 w-3" />
    case 'connecting':
    case 'reconnecting':
    case 'checking':
      return <Loader2 className="h-3 w-3 animate-spin" />
    case 'disconnected':
      return <WifiOff className="h-3 w-3" />
    case 'demo':
      return <FlaskConical className="h-3 w-3" />
    case 'unauthorized':
      return <KeyRound className="h-3 w-3" />
    default:
      return <AlertCircle className="h-3 w-3" />
  }
}

export function ConnectionStatus() {
  const { status, connectionCount, reconnect } = useConnectionStatus()
  const { url, health } = useConnection()

  return (
    <TooltipProvider>
      <Tooltip>
        <TooltipTrigger asChild>
          <Button
            variant="ghost"
            size="sm"
            className="h-8 gap-2 px-2"
            onClick={() => status === 'disconnected' && reconnect()}
            aria-label={`Daemon connection: ${LABELS[status]}`}
          >
            <div className={`h-2 w-2 rounded-full ${DOTS[status]}`} />
            <StatusIcon status={status} />
            <span className="hidden text-xs sm:inline">{LABELS[status]}</span>
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <div className="space-y-1 text-sm">
            <p className="font-medium">uds daemon</p>
            {status === 'demo' ? (
              <p>Sample data only. Run `uds daemon` then `uds connect`.</p>
            ) : (
              <>
                <p>Server: {url}</p>
                {health && <p>Host: {health.hostname} (v{health.version})</p>}
                <p>Live updates: {LABELS[status]}</p>
                {connectionCount > 1 && <p>Reconnected {connectionCount - 1} time(s)</p>}
                {status === 'disconnected' && <p className="text-xs text-muted-foreground">Click to reconnect</p>}
              </>
            )}
          </div>
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  )
}
