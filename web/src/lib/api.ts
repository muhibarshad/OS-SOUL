import { Status, Snapshot, Machine, Package, DashboardMetrics, ActivityEvent, PackageStats, PackageDetail } from '@/types'

const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8888/api/v1'

class UdsClient {
  private baseUrl = API_BASE_URL

  private async request<T>(endpoint: string, options?: RequestInit): Promise<T> {
    const response = await fetch(`${this.baseUrl}${endpoint}`, {
      headers: {
        'Content-Type': 'application/json',
        ...options?.headers,
      },
      ...options,
    })

    if (!response.ok) {
      throw new Error(`API Error: ${response.status} ${response.statusText}`)
    }

    const result = await response.json()
    
    // Handle API response wrapper
    if (result && typeof result === 'object' && 'data' in result) {
      return result.data as T
    }
    
    return result as T
  }

  // Status endpoints
  async getStatus(): Promise<Status> {
    return this.request<Status>('/status')
  }

  async getDashboardMetrics(): Promise<DashboardMetrics> {
    return this.request<DashboardMetrics>('/metrics')
  }

  async getActivity(limit?: number): Promise<ActivityEvent[]> {
    const endpoint = limit ? `/activity?limit=${limit}` : '/activity'
    return this.request<ActivityEvent[]>(endpoint)
  }

  // Snapshot endpoints
  async getSnapshots(filters?: { machine?: string; tags?: string[]; dateFrom?: string; dateTo?: string }): Promise<Snapshot[]> {
    const params = new URLSearchParams()
    if (filters?.machine) params.append('machine', filters.machine)
    if (filters?.tags?.length) params.append('tags', filters.tags.join(','))
    if (filters?.dateFrom) params.append('dateFrom', filters.dateFrom)
    if (filters?.dateTo) params.append('dateTo', filters.dateTo)
    
    const endpoint = `/snapshots${params.toString() ? `?${params.toString()}` : ''}`
    return this.request<Snapshot[]>(endpoint)
  }

  async getSnapshot(id: string): Promise<Snapshot> {
    return this.request<Snapshot>(`/snapshots/${id}`)
  }

  async createSnapshot(options: {
    message?: string
    description?: string
    tags?: string[]
    encrypt?: boolean
  }): Promise<Snapshot> {
    return this.request<Snapshot>('/snapshots', {
      method: 'POST',
      body: JSON.stringify({
        description: options.description || options.message || 'Snapshot created via web UI',
        capture_packages: true,
        capture_dotfiles: true,
        capture_desktop: false,
        capture_vault: false,
        tags: options.tags || [],
        encrypt: options.encrypt || false
      })
    })
  }

  async deleteSnapshot(id: string): Promise<void> {
    return this.request<void>(`/snapshots/${id}`, {
      method: 'DELETE'
    })
  }

  async compareSnapshots(snapshotA: string, snapshotB: string): Promise<any> {
    return this.request<any>(`/snapshots/${snapshotA}/diff/${snapshotB}`)
  }

  // Sync endpoints
  async triggerSync(options?: { force?: boolean }): Promise<void> {
    return this.request<void>('/sync/trigger', {
      method: 'POST',
      body: JSON.stringify(options || {})
    })
  }

  async getSyncStatus(): Promise<any> {
    return this.request<any>('/sync/status')
  }

  // Restore endpoints
  async restoreSnapshot(snapshotId: string, options?: {
    overwrite?: boolean
    create_backups?: boolean
  }): Promise<any> {
    return this.request<any>('/restore', {
      method: 'POST',
      body: JSON.stringify({
        snapshot_id: snapshotId,
        restore_packages: true,
        restore_dotfiles: true,
        restore_desktop: true,
        restore_vault: false,
        overwrite: options?.overwrite || false,
        create_backups: options?.create_backups !== false
      })
    })
  }

  async getRestoreStatus(operationId: string): Promise<any> {
    return this.request<any>(`/restore/status/${operationId}`)
  }

  // Package endpoints
  async getPackages(): Promise<Package[]> {
    return this.request<Package[]>('/packages')
  }

  async getPackageStats(): Promise<PackageStats> {
    return this.request<PackageStats>('/packages/stats')
  }

  async getPackageDetail(name: string): Promise<PackageDetail> {
    return this.request<PackageDetail>(`/packages/${name}`)
  }

  // File endpoints
  async getFiles(): Promise<any[]> {
    return this.request<any[]>('/files')
  }

  async getFileContent(path: string): Promise<any> {
    return this.request<any>(`/files/content?path=${encodeURIComponent(path)}`)
  }

  async updateFileContent(path: string, content: string): Promise<void> {
    return this.request<void>('/files/content', {
      method: 'PUT',
      body: JSON.stringify({ path, content })
    })
  }

  // Machine endpoints
  async getMachines(): Promise<Machine[]> {
    return this.request<Machine[]>('/machines')
  }

  // Vault endpoints
  async getVaultItems(): Promise<any[]> {
    return this.request<any[]>('/vault/list')
  }

  async unlockVault(passphrase: string): Promise<void> {
    return this.request<void>('/vault/unlock', {
      method: 'POST',
      body: JSON.stringify({ passphrase })
    })
  }
}

export const udsClient = new UdsClient()
export default udsClient