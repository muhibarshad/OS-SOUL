"use client"

import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import { useConnectionStatus } from '@/components/providers/websocket-provider'
import { 
  Wifi, 
  WifiOff, 
  Loader2, 
  RefreshCw,
  AlertCircle 
} from 'lucide-react'
import { useState } from 'react'

export function ConnectionStatus() {
  const { connected, connecting, reconnecting, connectionCount, status } = useConnectionStatus()
  const [showDetails, setShowDetails] = useState(false)

  const getStatusColor = () => {
    switch (status) {
      case 'connected':
        return 'bg-green-500'
      case 'connecting':
      case 'reconnecting':
        return 'bg-yellow-500'
      case 'disconnected':
        return 'bg-red-500'
      default:
        return 'bg-gray-500'
    }
  }

  const getStatusIcon = () => {
    switch (status) {
      case 'connected':
        return <Wifi className="h-3 w-3" />
      case 'connecting':
      case 'reconnecting':
        return <Loader2 className="h-3 w-3 animate-spin" />
      case 'disconnected':
        return <WifiOff className="h-3 w-3" />
      default:
        return <AlertCircle className="h-3 w-3" />
    }
  }

  const getStatusText = () => {
    switch (status) {
      case 'connected':
        return 'Connected'
      case 'connecting':
        return 'Connecting...'
      case 'reconnecting':
        return 'Reconnecting...'
      case 'disconnected':
        return 'Disconnected'
      default:
        return 'Unknown'
    }
  }

  return (
    <TooltipProvider>
      <Tooltip>
        <TooltipTrigger asChild>
          <Button
            variant="ghost"
            size="sm"
            className="h-8 px-2 gap-2"
            onClick={() => setShowDetails(!showDetails)}
          >
            <div className={`w-2 h-2 rounded-full ${getStatusColor()}`} />
            {getStatusIcon()}
            <span className="text-xs hidden sm:inline">
              {getStatusText()}
            </span>
            {connectionCount > 1 && (
              <Badge variant="secondary" className="h-4 px-1 text-xs">
                {connectionCount}
              </Badge>
            )}
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <div className="space-y-2">
            <p className="font-medium">UDS Server Connection</p>
            <div className="text-sm space-y-1">
              <p>Status: {getStatusText()}</p>
              <p>Connections: {connectionCount}</p>
              <p>Server: ws://localhost:8888/ws</p>
            </div>
            {status === 'disconnected' && (
              <p className="text-xs text-muted-foreground">
                Click to reconnect
              </p>
            )}
          </div>
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  )
}
