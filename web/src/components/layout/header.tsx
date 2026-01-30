"use client"
"use client"
'use client'

import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { ThemeToggle } from '@/components/shared/theme-toggle'
import { useAppStore } from '@/lib/store'
import { useStatus } from '@/hooks/use-api'
import { useWebSocket } from '@/lib/websocket'
import { Menu, Bell, Wifi, WifiOff } from 'lucide-react'
import { formatDistanceToNow } from 'date-fns'

export function Header() {
  const { sidebarOpen, setSidebarOpen } = useAppStore()
  const { data: status } = useStatus()
  const { isConnected } = useWebSocket()

  return (
    <header className="sticky top-0 z-40 border-b bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/60">
      <div className="flex h-16 items-center px-4">
        <Button
          variant="ghost"
          size="sm"
          onClick={() => setSidebarOpen(!sidebarOpen)}
          className="mr-4"
        >
          <Menu className="h-4 w-4" />
        </Button>

        <div className="flex-1" />

        <div className="flex items-center space-x-4">
          {status && (
            <div className="flex items-center space-x-2 text-sm">
              <Badge variant={status.sync_status === 'idle' ? 'default' : 'secondary'}>
                {status.sync_status}
              </Badge>
              {status.last_sync && (
                <span className="text-muted-foreground">
                  {formatDistanceToNow(new Date(status.last_sync), { addSuffix: true })}
                </span>
              )}
            </div>
          )}

          <div className="flex items-center space-x-2">
            {isConnected ? (
              <Wifi className="h-4 w-4 text-green-500" />
            ) : (
              <WifiOff className="h-4 w-4 text-red-500" />
            )}
          </div>

          <ThemeToggle />

          <Button variant="ghost" size="sm">
            <Bell className="h-4 w-4" />
          </Button>
        </div>
      </div>
    </header>
  )
}