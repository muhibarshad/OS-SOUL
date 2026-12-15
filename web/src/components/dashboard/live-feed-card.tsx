'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { ScrollArea } from '@/components/ui/scroll-area'
import { useWebSocketContext } from '@/components/providers/websocket-provider'
import { AnimatePresence, motion } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { Radio, FileText, Camera, RefreshCw, RotateCcw, Package, Activity } from 'lucide-react'
import type { FeedItem } from '@/lib/websocket'

function iconFor(type: FeedItem['type']) {
  if (type === 'file_changed') return FileText
  if (type.startsWith('snapshot')) return Camera
  if (type.startsWith('sync')) return RefreshCw
  if (type.startsWith('restore')) return RotateCcw
  if (type === 'packages_changed') return Package
  return Activity
}

const LEVEL_CLASS: Record<FeedItem['level'], string> = {
  info: 'text-blue-500',
  success: 'text-green-500',
  error: 'text-red-500',
}

/** Recent live events from the daemon WebSocket (or simulated ones in demo mode). */
export function LiveFeedCard() {
  const { feed, demo, connected, operation } = useWebSocketContext()

  return (
    <Card className="h-full">
      <CardHeader>
        <CardTitle className="flex items-center justify-between">
          <span className="flex items-center gap-2">
            <Radio className={`h-5 w-5 ${connected || demo ? 'text-green-500' : 'text-muted-foreground'}`} />
            Live Events
          </span>
          {demo ? (
            <Badge variant="outline" className="border-amber-500 text-amber-600">
              Demo (simulated)
            </Badge>
          ) : (
            <Badge variant={connected ? 'default' : 'secondary'}>{connected ? 'Live' : 'Offline'}</Badge>
          )}
        </CardTitle>
      </CardHeader>
      <CardContent>
        {operation && (
          <div className="mb-4 rounded-lg bg-muted/50 p-3 text-sm">
            <div className="flex justify-between">
              <span className="font-medium capitalize">{operation.kind} in progress</span>
              <span>{operation.progress}%</span>
            </div>
            <p className="text-xs text-muted-foreground">{operation.stage}</p>
          </div>
        )}
        {feed.length === 0 ? (
          <div className="py-8 text-center text-sm text-muted-foreground">
            <Radio className="mx-auto mb-3 h-10 w-10 opacity-40" />
            <p>No events yet</p>
            <p className="text-xs">Edits to tracked files and snapshot/sync progress show up here.</p>
          </div>
        ) : (
          <ScrollArea className="h-80 pr-3">
            <ul className="space-y-2">
              <AnimatePresence initial={false}>
                {feed.map((item) => {
                  const Icon = iconFor(item.type)
                  return (
                    <motion.li
                      key={item.id}
                      initial={{ opacity: 0, y: -8 }}
                      animate={{ opacity: 1, y: 0 }}
                      className="flex items-start gap-3 rounded-md p-2 hover:bg-muted/50"
                    >
                      <Icon className={`mt-0.5 h-4 w-4 shrink-0 ${LEVEL_CLASS[item.level]}`} />
                      <div className="min-w-0 flex-1">
                        <p className="truncate font-mono text-xs" title={item.title}>
                          {item.title}
                        </p>
                        {item.detail && <p className="truncate text-xs text-muted-foreground">{item.detail}</p>}
                        <p className="text-[11px] text-muted-foreground">
                          {formatDistanceToNow(new Date(item.timestamp), { addSuffix: true })}
                          {item.demo && ' · demo'}
                        </p>
                      </div>
                    </motion.li>
                  )
                })}
              </AnimatePresence>
            </ul>
          </ScrollArea>
        )}
      </CardContent>
    </Card>
  )
}
