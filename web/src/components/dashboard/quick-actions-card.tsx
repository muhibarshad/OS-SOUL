"use client"
'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { udsClient } from '@/lib/api'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { motion } from 'framer-motion'
import { toast } from 'sonner'
import { 
  Camera, 
  RefreshCw, 
  Eye, 
  Shield,
  Zap
} from 'lucide-react'
import { useRouter } from 'next/navigation'

const quickActions = [
  {
    id: 'capture',
    label: 'Capture Snapshot',
    description: 'Create a new snapshot',
    icon: Camera,
    color: 'bg-blue-500 hover:bg-blue-600',
    action: 'capture'
  },
  {
    id: 'sync',
    label: 'Sync Now',
    description: 'Synchronize with remote',
    icon: RefreshCw,
    color: 'bg-green-500 hover:bg-green-600',
    action: 'sync'
  },
  {
    id: 'snapshots',
    label: 'View Snapshots',
    description: 'Browse all snapshots',
    icon: Eye,
    color: 'bg-purple-500 hover:bg-purple-600',
    action: 'navigate',
    path: '/snapshots'
  },
  {
    id: 'vault',
    label: 'Open Vault',
    description: 'Access secure storage',
    icon: Shield,
    color: 'bg-orange-500 hover:bg-orange-600',
    action: 'navigate',
    path: '/vault'
  }
]

export function QuickActionsCard() {
  const router = useRouter()
  const queryClient = useQueryClient()

  const createSnapshotMutation = useMutation({
    mutationFn: () => udsClient.createSnapshot('Quick snapshot from dashboard'),
    onSuccess: (snapshot) => {
      toast.success('Snapshot created successfully', {
        description: `Snapshot ${snapshot.id.slice(0, 8)} is being processed`,
      })
      queryClient.invalidateQueries({ queryKey: ['snapshots'] })
      queryClient.invalidateQueries({ queryKey: ['status'] })
      queryClient.invalidateQueries({ queryKey: ['activity'] })
    },
    onError: (error) => {
      toast.error('Failed to create snapshot', {
        description: error.message,
      })
    },
  })

  const triggerSyncMutation = useMutation({
    mutationFn: () => udsClient.triggerSync(),
    onSuccess: () => {
      toast.success('Sync started successfully')
      queryClient.invalidateQueries({ queryKey: ['status'] })
      queryClient.invalidateQueries({ queryKey: ['activity'] })
    },
    onError: (error) => {
      toast.error('Failed to start sync', {
        description: error.message,
      })
    },
  })

  const handleAction = (action: string, path?: string) => {
    switch (action) {
      case 'capture':
        createSnapshotMutation.mutate()
        break
      case 'sync':
        triggerSyncMutation.mutate()
        break
      case 'navigate':
        if (path) {
          router.push(path)
        }
        break
    }
  }

  const isLoading = (actionId: string) => {
    switch (actionId) {
      case 'capture':
        return createSnapshotMutation.isPending
      case 'sync':
        return triggerSyncMutation.isPending
      default:
        return false
    }
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5, delay: 0.2 }}
    >
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Zap className="h-5 w-5" />
            Quick Actions
          </CardTitle>
        </CardHeader>
        <CardContent>
          <div className="grid grid-cols-1 gap-3">
            {quickActions.map((action, index) => {
              const Icon = action.icon
              const loading = isLoading(action.id)
              
              return (
                <motion.div
                  key={action.id}
                  initial={{ opacity: 0, x: -20 }}
                  animate={{ opacity: 1, x: 0 }}
                  transition={{ duration: 0.3, delay: index * 0.1 }}
                >
                  <Button
                    variant="outline"
                    className="w-full h-auto p-4 justify-start hover:shadow-md transition-all duration-200"
                    onClick={() => handleAction(action.action, action.path)}
                    disabled={loading}
                  >
                    <motion.div
                      className="flex items-center gap-3 w-full"
                      whileHover={{ x: 4 }}
                      transition={{ type: "spring", stiffness: 300 }}
                    >
                      <div className={`p-2 rounded-lg ${action.color} text-white`}>
                        <Icon className={`h-4 w-4 ${loading ? 'animate-spin' : ''}`} />
                      </div>
                      <div className="text-left">
                        <div className="font-medium">{action.label}</div>
                        <div className="text-xs text-muted-foreground">
                          {action.description}
                        </div>
                      </div>
                    </motion.div>
                  </Button>
                </motion.div>
              )
            })}
          </div>

          {/* Additional Quick Stats */}
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            transition={{ duration: 0.5, delay: 0.6 }}
            className="mt-6 p-4 bg-muted/50 rounded-lg"
          >
            <h4 className="text-sm font-medium mb-3">Quick Stats</h4>
            <div className="grid grid-cols-2 gap-4 text-sm">
              <div>
                <p className="text-muted-foreground">Today</p>
                <p className="font-medium">2 snapshots</p>
              </div>
              <div>
                <p className="text-muted-foreground">This week</p>
                <p className="font-medium">8 snapshots</p>
              </div>
            </div>
          </motion.div>
        </CardContent>
      </Card>
    </motion.div>
  )
}