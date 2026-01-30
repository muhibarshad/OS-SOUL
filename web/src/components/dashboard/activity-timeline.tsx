'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { StatusBadge } from '@/components/shared/status-badge'
import { useActivity } from '@/hooks/use-api'
import { motion, AnimatePresence } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { 
  Camera, 
  Download, 
  Upload, 
  RefreshCw, 
  Activity,
  Clock,
  ExternalLink
} from 'lucide-react'
import Link from 'next/link'

const activityIcons = {
  capture: Camera,
  restore: Download,
  push: Upload,
  pull: Download,
  sync: RefreshCw,
  snapshot: Camera, // Added snapshot type
}

const activityColors = {
  capture: 'text-blue-500',
  restore: 'text-green-500',
  push: 'text-purple-500',
  pull: 'text-orange-500',
  sync: 'text-cyan-500',
  snapshot: 'text-blue-500', // Added snapshot type
}

export function ActivityTimeline() {
  const { data: activities, isLoading } = useActivity()

  if (isLoading) {
    return (
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Activity className="h-5 w-5" />
            Recent Activity
          </CardTitle>
        </CardHeader>
        <CardContent>
          <div className="space-y-4">
            {Array.from({ length: 5 }).map((_, i) => (
              <div key={i} className="flex items-start gap-4">
                <Skeleton className="h-10 w-10 rounded-full" />
                <div className="flex-1 space-y-2">
                  <Skeleton className="h-4 w-48" />
                  <Skeleton className="h-3 w-32" />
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
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5, delay: 0.1 }}
    >
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Activity className="h-5 w-5" />
            Recent Activity
          </CardTitle>
        </CardHeader>
        <CardContent>
          {activities && activities.length > 0 ? (
            <div className="space-y-4">
              <AnimatePresence>
                {activities.map((activity, index) => {
                  const Icon = activityIcons[activity.type] || Activity
                  const colorClass = activityColors[activity.type] || 'text-gray-500'
                  
                  return (
                    <motion.div
                      key={activity.id}
                      initial={{ opacity: 0, x: -20 }}
                      animate={{ opacity: 1, x: 0 }}
                      exit={{ opacity: 0, x: 20 }}
                      transition={{ duration: 0.3, delay: index * 0.05 }}
                      className="group relative"
                    >
                      <div className="flex items-start gap-4 p-3 rounded-lg hover:bg-muted/50 transition-colors cursor-pointer">
                        {/* Timeline line */}
                        {index < activities.length - 1 && (
                          <div className="absolute left-7 top-12 w-px h-8 bg-border" />
                        )}
                        
                        {/* Icon */}
                        <motion.div 
                          className={`flex items-center justify-center w-10 h-10 rounded-full bg-background border-2 ${colorClass.replace('text-', 'border-')} relative z-10`}
                          whileHover={{ scale: 1.1 }}
                          transition={{ type: "spring", stiffness: 300 }}
                        >
                          <Icon className={`h-4 w-4 ${colorClass}`} />
                        </motion.div>

                        {/* Content */}
                        <div className="flex-1 min-w-0">
                          <div className="flex items-center justify-between mb-1">
                            <p className="text-sm font-medium capitalize">
                              {activity.type} {activity.type === 'capture' ? 'Snapshot' : 'Operation'}
                            </p>
                            <StatusBadge status={activity.status} />
                          </div>
                          
                          {activity.message && (
                            <p className="text-sm text-muted-foreground mb-2">
                              {activity.message}
                            </p>
                          )}
                          
                          <div className="flex items-center gap-4 text-xs text-muted-foreground">
                            <div className="flex items-center gap-1">
                              <Clock className="h-3 w-3" />
                              {formatDistanceToNow(new Date(activity.timestamp), { addSuffix: true })}
                            </div>
                            <div>
                              Duration: {activity.duration.toFixed(1)}s
                            </div>
                            {activity.snapshot_id && (
                              <Button
                                variant="ghost"
                                size="sm"
                                className="h-auto p-0 text-xs"
                                asChild
                              >
                                <Link href={`/snapshots/${activity.snapshot_id}`}>
                                  <ExternalLink className="h-3 w-3 mr-1" />
                                  View Snapshot
                                </Link>
                              </Button>
                            )}
                          </div>
                        </div>
                      </div>
                    </motion.div>
                  )
                })}
              </AnimatePresence>
            </div>
          ) : (
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              className="text-center py-8 text-muted-foreground"
            >
              <Activity className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p>No recent activity</p>
              <p className="text-xs">Activity will appear here as you use UDS</p>
            </motion.div>
          )}
        </CardContent>
      </Card>
    </motion.div>
  )
}