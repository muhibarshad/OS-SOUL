// Mock data for development when API is not available
import { CaptureSession, SystemStats, DashboardMetrics, ChartData } from '@/types'
import { subDays, format } from 'date-fns'

export const mockDashboardMetrics: DashboardMetrics = {
  sessionsToday: 3,
  sessionsThisWeek: 15,
  sessionsThisMonth: 42,
  averageSessionSize: 127,
  mostCapturedType: 'dotfiles',
  syncHealth: 95,
}

export const mockSystemStats: SystemStats = {
  totalSessions: 156,
  totalItems: 19847,
  totalSize: 2.4 * 1024 * 1024 * 1024, // 2.4GB in bytes
  lastSync: new Date(Date.now() - 1000 * 60 * 15), // 15 minutes ago
  syncStatus: 'synced',
}

export const mockChartData: ChartData[] = Array.from({ length: 7 }, (_, i) => {
  const date = subDays(new Date(), 6 - i)
  return {
    date: format(date, 'yyyy-MM-dd'),
    sessions: Math.floor(Math.random() * 8) + 1,
    items: Math.floor(Math.random() * 500) + 50,
    size: Math.floor(Math.random() * 100) + 10,
  }
})

export const mockCaptureSessions: CaptureSession[] = [
  {
    id: '1',
    timestamp: new Date(Date.now() - 1000 * 60 * 30), // 30 minutes ago
    type: 'dotfiles',
    status: 'completed',
    itemsCount: 47,
    size: 1024 * 23, // 23KB
    duration: 2.3,
  },
  {
    id: '2',
    timestamp: new Date(Date.now() - 1000 * 60 * 60 * 2), // 2 hours ago
    type: 'packages',
    status: 'completed',
    itemsCount: 156,
    size: 1024 * 89, // 89KB
    duration: 5.7,
  },
  {
    id: '3',
    timestamp: new Date(Date.now() - 1000 * 60 * 60 * 4), // 4 hours ago
    type: 'desktop',
    status: 'failed',
    itemsCount: 0,
    size: 0,
    duration: 0.5,
  },
  {
    id: '4',
    timestamp: new Date(Date.now() - 1000 * 60 * 60 * 6), // 6 hours ago
    type: 'vault',
    status: 'completed',
    itemsCount: 12,
    size: 1024 * 156, // 156KB
    duration: 1.2,
  },
]