import { Badge } from '@/components/ui/badge'
import { cn } from '@/lib/utils'

interface StatusBadgeProps {
  status: 'completed' | 'failed' | 'in_progress' | 'pending' | 'synced' | 'error' | 'idle' | 'syncing' | 'conflicts'
  className?: string
}

const statusConfig = {
  completed: { variant: 'default' as const, label: 'Completed' },
  failed: { variant: 'destructive' as const, label: 'Failed' },
  in_progress: { variant: 'secondary' as const, label: 'In Progress' },
  pending: { variant: 'secondary' as const, label: 'Pending' },
  synced: { variant: 'default' as const, label: 'Synced' },
  error: { variant: 'destructive' as const, label: 'Error' },
  idle: { variant: 'outline' as const, label: 'Idle' },
  syncing: { variant: 'secondary' as const, label: 'Syncing' },
  conflicts: { variant: 'destructive' as const, label: 'Conflicts' },
}

export function StatusBadge({ status, className }: StatusBadgeProps) {
  const config = statusConfig[status] || { variant: 'outline' as const, label: status || 'Unknown' }
  
  return (
    <Badge variant={config.variant} className={cn(className)}>
      {config.label}
    </Badge>
  )
}