import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Skeleton } from '@/components/ui/skeleton'
import { useCaptureSessions } from '@/hooks/use-dashboard-data'
import { formatDistanceToNow } from 'date-fns'
import { 
  Monitor, 
  FileText, 
  Package, 
  Shield, 
  CheckCircle, 
  XCircle, 
  Clock 
} from 'lucide-react'

const typeIcons = {
  desktop: Monitor,
  dotfiles: FileText,
  packages: Package,
  vault: Shield,
}

const statusColors = {
  completed: 'default',
  failed: 'destructive',
  in_progress: 'secondary',
} as const

const statusIcons = {
  completed: CheckCircle,
  failed: XCircle,
  in_progress: Clock,
}

export function RecentSessions() {
  const { data: sessions, isLoading } = useCaptureSessions()

  if (isLoading) {
    return (
      <Card className="col-span-3">
        <CardHeader>
          <CardTitle>Recent Sessions</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="space-y-4">
            {Array.from({ length: 5 }).map((_, i) => (
              <div key={i} className="flex items-center space-x-4">
                <Skeleton className="h-10 w-10 rounded-full" />
                <div className="space-y-2 flex-1">
                  <Skeleton className="h-4 w-32" />
                  <Skeleton className="h-3 w-24" />
                </div>
                <Skeleton className="h-6 w-16" />
              </div>
            ))}
          </div>
        </CardContent>
      </Card>
    )
  }

  return (
    <Card className="col-span-3">
      <CardHeader>
        <CardTitle>Recent Sessions</CardTitle>
      </CardHeader>
      <CardContent>
        <div className="space-y-4">
          {sessions?.slice(0, 8).map((session) => {
            const TypeIcon = typeIcons[session.type]
            const StatusIcon = statusIcons[session.status]
            
            return (
              <div key={session.id} className="flex items-center space-x-4">
                <div className="flex items-center justify-center w-10 h-10 rounded-full bg-muted">
                  <TypeIcon className="h-5 w-5" />
                </div>
                <div className="flex-1 space-y-1">
                  <div className="flex items-center space-x-2">
                    <p className="text-sm font-medium capitalize">
                      {session.type} Capture
                    </p>
                    <StatusIcon className="h-3 w-3" />
                  </div>
                  <div className="flex items-center space-x-2 text-xs text-muted-foreground">
                    <span>{session.itemsCount} items</span>
                    <span>•</span>
                    <span>{(session.size / 1024).toFixed(1)}KB</span>
                    <span>•</span>
                    <span>{formatDistanceToNow(new Date(session.timestamp), { addSuffix: true })}</span>
                  </div>
                </div>
                <Badge variant={statusColors[session.status]}>
                  {session.status.replace('_', ' ')}
                </Badge>
              </div>
            )
          })}
          {(!sessions || sessions.length === 0) && (
            <div className="text-center py-8 text-muted-foreground">
              <Monitor className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p>No capture sessions yet</p>
              <p className="text-xs">Start your first capture to see activity here</p>
            </div>
          )}
        </div>
      </CardContent>
    </Card>
  )
}