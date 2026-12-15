'use client'

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { udsClient } from '@/lib/api'
import { useApiReady } from '@/lib/connection'
import { useAppStore } from '@/lib/store'
import type {
  ChartRange,
  DeepPartial,
  FilesRestoreRequest,
  RestoreRequest,
  UdsSettings,
  VaultSecret,
} from '@/types'

export interface SnapshotFilters {
  machine?: string
  tags?: string[]
  dateFrom?: string
  dateTo?: string
}

// ---------------------------------------------------------------------------
// Queries
// ---------------------------------------------------------------------------

export function useStatus() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['status'], queryFn: () => udsClient.getStatus(), enabled: ready, refetchInterval: 30_000 })
}

export function useDashboardMetrics() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['metrics'], queryFn: () => udsClient.getMetrics(), enabled: ready, refetchInterval: 60_000 })
}

export function useActivity(limit = 10) {
  const ready = useApiReady()
  return useQuery({ queryKey: ['activity', limit], queryFn: () => udsClient.getActivity(limit), enabled: ready })
}

export function useChartData() {
  const ready = useApiReady()
  const selected = useAppStore((s) => s.selectedTimeRange)
  const range: ChartRange = selected === '30d' || selected === '90d' ? selected : '7d'
  return useQuery({ queryKey: ['charts', range], queryFn: () => udsClient.getCharts(range), enabled: ready })
}

/** Only `machine` is filtered by the daemon; tags and dates are filtered here. */
export function useSnapshots(filters: SnapshotFilters = {}) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['snapshots', filters.machine ?? null],
    queryFn: () => udsClient.getSnapshots({ machine: filters.machine }),
    enabled: ready,
    select: (snapshots) =>
      snapshots.filter((s) => {
        if (filters.tags?.length && !filters.tags.every((t) => s.tags.includes(t))) return false
        const day = s.timestamp.slice(0, 10)
        if (filters.dateFrom && day < filters.dateFrom) return false
        if (filters.dateTo && day > filters.dateTo) return false
        return true
      }),
  })
}

export function useSnapshot(id: string | undefined) {
  const ready = useApiReady()
  return useQuery({ queryKey: ['snapshot', id], queryFn: () => udsClient.getSnapshot(id!), enabled: ready && !!id })
}

export function useSnapshotComparison(a: string | undefined, b: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['snapshot-diff', a, b],
    queryFn: () => udsClient.diffSnapshots(a!, b!),
    enabled: ready && !!a && !!b,
  })
}

export function useFileTree(snapshotId: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['snapshot-files', snapshotId],
    queryFn: () => udsClient.getSnapshotFiles(snapshotId!),
    enabled: ready && !!snapshotId,
  })
}

export function useFileContent(snapshotId: string | undefined, path: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['file-content', snapshotId, path],
    queryFn: () => udsClient.getSnapshotFileContent(snapshotId!, path!),
    enabled: ready && !!snapshotId && !!path,
  })
}

export function useFileHistory(snapshotId: string | undefined, path: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['file-history', snapshotId, path],
    queryFn: () => udsClient.getSnapshotFileHistory(snapshotId!, path!),
    enabled: ready && !!snapshotId && !!path,
  })
}

export function useLiveFile(path: string | undefined, enabled = true) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['live-file', path],
    queryFn: () => udsClient.getLiveFile(path!),
    enabled: ready && enabled && !!path,
    retry: false,
  })
}

export function usePackages(opts: { snapshot_id?: string; manager?: string; search?: string } = {}) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['packages', opts.snapshot_id ?? null, opts.manager ?? null, opts.search ?? null],
    queryFn: () => udsClient.getPackages(opts),
    enabled: ready,
  })
}

export function usePackageStats() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['package-stats'], queryFn: () => udsClient.getPackageStats(), enabled: ready })
}

export function usePackageDetail(manager: string | undefined, name: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['package-detail', manager, name],
    queryFn: () => udsClient.getPackageDetail(manager!, name!),
    enabled: ready && !!manager && !!name,
  })
}

export function useRestoreStatus(operationId: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['restore', operationId],
    queryFn: () => udsClient.getRestore(operationId!),
    enabled: ready && !!operationId,
  })
}

export function useMachines() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['machines'], queryFn: () => udsClient.getMachines(), enabled: ready, refetchInterval: 60_000 })
}

export function useCurrentMachine() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['current-machine'], queryFn: () => udsClient.getCurrentMachine(), enabled: ready })
}

export function useMachineSnapshots(id: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['machine-snapshots', id],
    queryFn: () => udsClient.getMachineSnapshots(id!),
    enabled: ready && !!id,
  })
}

export function useMachinePackages(id: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['machine-packages', id],
    queryFn: () => udsClient.getMachinePackages(id!),
    enabled: ready && !!id,
  })
}

export function useMachineComparison(a: string | undefined, b: string | undefined) {
  const ready = useApiReady()
  return useQuery({
    queryKey: ['machine-compare', a, b],
    queryFn: () => udsClient.compareMachines(a!, b!),
    enabled: ready && !!a && !!b && a !== b,
  })
}

export function useSyncStatus() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['sync-status'], queryFn: () => udsClient.getSyncStatus(), enabled: ready, refetchInterval: 30_000 })
}

export function useSettings() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['settings'], queryFn: () => udsClient.getSettings(), enabled: ready })
}

export function useVaultStatus() {
  const ready = useApiReady()
  return useQuery({ queryKey: ['vault-status'], queryFn: () => udsClient.getVaultStatus(), enabled: ready, refetchInterval: 30_000 })
}

export function useVaultSecrets(enabled = true) {
  const ready = useApiReady()
  return useQuery({ queryKey: ['vault-secrets'], queryFn: () => udsClient.getVaultSecrets(), enabled: ready && enabled })
}

export function useVaultAuditLog(enabled = true) {
  const ready = useApiReady()
  return useQuery({ queryKey: ['vault-audit'], queryFn: () => udsClient.getVaultAudit(), enabled: ready && enabled })
}

// ---------------------------------------------------------------------------
// Mutations (callers add their own toasts via mutate options)
// ---------------------------------------------------------------------------

function useInvalidate() {
  const qc = useQueryClient()
  return (...keys: string[][]) => Promise.all(keys.map((queryKey) => qc.invalidateQueries({ queryKey })))
}

export function useCreateSnapshot() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (input: { message?: string; tags?: string[] }) => udsClient.createSnapshot(input),
    onSuccess: () => invalidate(['snapshots'], ['status'], ['metrics'], ['activity'], ['machines'], ['charts'], ['sync-status']),
  })
}

export function useDeleteSnapshot() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (id: string) => udsClient.deleteSnapshot(id),
    onSuccess: () => invalidate(['snapshots'], ['status'], ['metrics'], ['machines'], ['machine-snapshots']),
  })
}

export function useTriggerSync() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: () => udsClient.triggerSync(),
    onSuccess: () => invalidate(['sync-status'], ['status'], ['snapshots'], ['machines'], ['activity']),
  })
}

export function useRestore() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (req: RestoreRequest) => udsClient.restore(req),
    onSuccess: (plan) => {
      if (!plan.dry_run) return invalidate(['activity'], ['live-file'], ['status'])
    },
  })
}

export function useRestoreFiles() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (req: FilesRestoreRequest) => udsClient.restoreFiles(req),
    onSuccess: () => invalidate(['live-file'], ['activity']),
  })
}

export function useWriteLiveFile() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: ({ path, content }: { path: string; content: string }) => udsClient.writeLiveFile(path, content),
    onSuccess: () => invalidate(['live-file']),
  })
}

export function useUpdateSettings() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (patch: DeepPartial<UdsSettings>) => udsClient.updateSettings(patch),
    onSuccess: (settings) => {
      qc.setQueryData(['settings'], settings)
      qc.invalidateQueries({ queryKey: ['sync-status'] })
    },
  })
}

export function useResetSettings() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: () => udsClient.resetSettings(),
    onSuccess: (settings) => qc.setQueryData(['settings'], settings),
  })
}

export function useTestSync() {
  return useMutation({ mutationFn: (remoteUrl: string) => udsClient.testSync(remoteUrl) })
}

const VAULT_KEYS = [['vault-status'], ['vault-secrets'], ['vault-audit'], ['status'], ['settings']]

export function useUnlockVault() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (passphrase: string) => udsClient.unlockVault(passphrase),
    onSuccess: () => invalidate(...VAULT_KEYS),
  })
}

export function useLockVault() {
  const invalidate = useInvalidate()
  return useMutation({ mutationFn: () => udsClient.lockVault(), onSuccess: () => invalidate(...VAULT_KEYS) })
}

export function useAddVaultSecret() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (input: { name: string; category: VaultSecret['category']; file_path: string }) =>
      udsClient.addVaultSecret(input),
    onSuccess: () => invalidate(['vault-secrets'], ['vault-audit']),
  })
}

export function useDeleteVaultSecret() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (id: string) => udsClient.deleteVaultSecret(id),
    onSuccess: () => invalidate(['vault-secrets'], ['vault-audit']),
  })
}

export function useRestoreVaultSecret() {
  const invalidate = useInvalidate()
  return useMutation({
    mutationFn: (id: string) => udsClient.restoreVaultSecret(id),
    onSuccess: () => invalidate(['vault-audit']),
  })
}
