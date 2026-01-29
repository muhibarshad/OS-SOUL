import { useQuery } from '@tanstack/react-query'
import { udsClient } from '@/lib/api'
import { useAppStore } from '@/lib/store'

export function useStatus() {
  return useQuery({
    queryKey: ['status'],
    queryFn: () => udsClient.getStatus(),
    refetchInterval: 5000, // Poll every 5 seconds
  })
}

export function useActivity() {
  return useQuery({
    queryKey: ['activity'],
    queryFn: () => udsClient.getActivity(10),
    refetchInterval: 10000, // Poll every 10 seconds
  })
}

export function useSnapshots() {
  return useQuery({
    queryKey: ['snapshots'],
    queryFn: () => udsClient.getSnapshots(),
    refetchInterval: 10000, // 10 seconds
  })
}

export function useSnapshot(id: string) {
  return useQuery({
    queryKey: ['snapshot', id],
    queryFn: () => udsClient.getSnapshot(id),
    enabled: !!id,
  })
}

export function useMachines() {
  return useQuery({
    queryKey: ['machines'],
    queryFn: () => udsClient.getMachines(),
    refetchInterval: 60000, // 1 minute
  })
}

export function usePackages(snapshotId?: string) {
  return useQuery({
    queryKey: ['packages', snapshotId],
    queryFn: () => udsClient.getPackages(snapshotId),
    refetchInterval: 60000,
  })
}

export function useFiles(snapshotId: string, path?: string) {
  return useQuery({
    queryKey: ['files', snapshotId, path],
    queryFn: () => udsClient.getFiles(snapshotId, path),
    enabled: !!snapshotId,
  })
}

export function useVaultEntries(snapshotId?: string) {
  return useQuery({
    queryKey: ['vault', snapshotId],
    queryFn: () => udsClient.getVaultEntries(snapshotId),
    refetchInterval: 60000,
  })
}

export function useDashboardMetrics() {
  return useQuery({
    queryKey: ['dashboard-metrics'],
    queryFn: () => udsClient.getDashboardMetrics(),
    refetchInterval: 30000,
  })
}

export function useChartData() {
  const { selectedTimeRange } = useAppStore()
  
  return useQuery({
    queryKey: ['chart-data', selectedTimeRange],
    queryFn: () => udsClient.getChartData(selectedTimeRange),
    refetchInterval: 60000,
  })
}