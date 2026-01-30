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

export function useSnapshots(filters?: { machine?: string; tags?: string[]; dateFrom?: string; dateTo?: string }) {
  return useQuery({
    queryKey: ['snapshots', filters],
    queryFn: () => udsClient.getSnapshots(filters),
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

export function useSnapshotComparison(snapshotA: string, snapshotB: string) {
  return useQuery({
    queryKey: ['snapshot-comparison', snapshotA, snapshotB],
    queryFn: () => udsClient.compareSnapshots(snapshotA, snapshotB),
    enabled: !!snapshotA && !!snapshotB,
  })
}

export function useRestoreStatus(operationId: string) {
  return useQuery({
    queryKey: ['restore-status', operationId],
    queryFn: () => udsClient.getRestoreStatus(operationId),
    enabled: !!operationId,
    refetchInterval: 2000, // Poll every 2 seconds during restore
  })
}

export function useMachines() {
  return useQuery({
    queryKey: ['machines'],
    queryFn: () => udsClient.getMachines(),
    refetchInterval: 60000, // 1 minute
  })
}

export function usePackages(snapshotId?: string, filters?: { manager?: string; search?: string }) {
  return useQuery({
    queryKey: ['packages', snapshotId, filters],
    queryFn: () => udsClient.getPackages(snapshotId, filters),
    refetchInterval: 60000,
  })
}

export function usePackageDetail(packageName: string, manager: string) {
  return useQuery({
    queryKey: ['package-detail', packageName, manager],
    queryFn: () => udsClient.getPackageDetail(packageName, manager),
    enabled: !!packageName && !!manager,
  })
}

export function usePackageStats() {
  return useQuery({
    queryKey: ['package-stats'],
    queryFn: () => udsClient.getPackageStats(),
    refetchInterval: 300000, // 5 minutes
  })
}

export function useFiles(snapshotId: string, path?: string) {
  return useQuery({
    queryKey: ['files', snapshotId, path],
    queryFn: () => udsClient.getFiles(snapshotId, path),
    enabled: !!snapshotId,
  })
}

export function useFileTree(snapshotId: string) {
  return useQuery({
    queryKey: ['file-tree', snapshotId],
    queryFn: () => udsClient.getFileTree(snapshotId),
    enabled: !!snapshotId,
  })
}

export function useFileContent(snapshotId: string, filePath: string) {
  return useQuery({
    queryKey: ['file-content', snapshotId, filePath],
    queryFn: () => udsClient.getFileContent(snapshotId, filePath),
    enabled: !!snapshotId && !!filePath,
  })
}

export function useFileHistory(snapshotId: string, filePath: string) {
  return useQuery({
    queryKey: ['file-history', snapshotId, filePath],
    queryFn: () => udsClient.getFileHistory(snapshotId, filePath),
    enabled: !!snapshotId && !!filePath,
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

export function useSettings() {
  return useQuery({
    queryKey: ['settings'],
    queryFn: () => udsClient.getSettings(),
    refetchInterval: 300000, // 5 minutes
  })
}

export function useVaultStatus() {
  return useQuery({
    queryKey: ['vault-status'],
    queryFn: () => udsClient.getVaultStatus(),
    refetchInterval: 30000, // 30 seconds
  })
}

export function useVaultSecrets() {
  return useQuery({
    queryKey: ['vault-secrets'],
    queryFn: () => udsClient.getVaultSecrets(),
    refetchInterval: 60000, // 1 minute
  })
}

export function useVaultAuditLog() {
  return useQuery({
    queryKey: ['vault-audit-log'],
    queryFn: () => udsClient.getVaultAuditLog(),
    refetchInterval: 60000, // 1 minute
  })
}