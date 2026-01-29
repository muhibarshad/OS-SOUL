import { Status, Snapshot, Machine, Package, FileEntry, VaultEntry, DashboardMetrics, ChartData, ActivityEvent } from '@/types'

const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8888/api/v1'

class UdsClient {
  private baseUrl = API_BASE_URL

  private async request<T>(endpoint: string, options?: RequestInit): Promise<T> {
    try {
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

      return response.json()
    } catch (error) {
      // In development, return mock data when API is not available
      if (process.env.NODE_ENV === 'development') {
        return this.getMockData(endpoint) as T
      }
      throw error
    }
  }

  private getMockData(endpoint: string): any {
    // Mock data for development
    const mockStatus: Status = {
      version: '0.1.0',
      uptime: 3600,
      last_sync: new Date(Date.now() - 1000 * 60 * 15).toISOString(), // 15 minutes ago
      sync_status: 'idle',
      total_snapshots: 15,
      hostname: 'dev-laptop',
      vault_status: 'locked',
      total_files: 12470,
      sync_progress: undefined
    }

    const mockSnapshots: Snapshot[] = [
      {
        id: '1',
        timestamp: new Date().toISOString(),
        message: 'Daily backup',
        machine_id: 'dev-machine',
        size: 1024 * 1024 * 50, // 50MB
        file_count: 1247,
        package_count: 156,
        status: 'completed',
        sync_status: 'synced'
      },
      {
        id: '2',
        timestamp: new Date(Date.now() - 1000 * 60 * 60 * 2).toISOString(),
        message: 'Before major update',
        machine_id: 'dev-machine',
        size: 1024 * 1024 * 45,
        file_count: 1203,
        package_count: 148,
        status: 'completed',
        sync_status: 'synced'
      }
    ]

    const mockActivity: ActivityEvent[] = [
      {
        id: '1',
        type: 'capture',
        timestamp: new Date().toISOString(),
        duration: 2.3,
        status: 'completed',
        message: 'Daily backup snapshot created',
        snapshot_id: '1'
      },
      {
        id: '2',
        type: 'sync',
        timestamp: new Date(Date.now() - 1000 * 60 * 15).toISOString(),
        duration: 5.7,
        status: 'completed',
        message: 'Synchronized with remote'
      },
      {
        id: '3',
        type: 'push',
        timestamp: new Date(Date.now() - 1000 * 60 * 30).toISOString(),
        duration: 3.2,
        status: 'completed',
        message: 'Pushed changes to remote'
      },
      {
        id: '4',
        type: 'capture',
        timestamp: new Date(Date.now() - 1000 * 60 * 60 * 2).toISOString(),
        duration: 1.8,
        status: 'completed',
        message: 'Before major update',
        snapshot_id: '2'
      }
    ]

    const mockMachines: Machine[] = [
      {
        id: 'dev-machine',
        hostname: 'dev-laptop',
        os: 'Linux',
        arch: 'x86_64',
        last_seen: new Date().toISOString(),
        snapshot_count: 15
      }
    ]

    switch (endpoint) {
      case '/status':
        return mockStatus
      case '/snapshots':
        return mockSnapshots
      case '/activity':
        return mockActivity
      case '/machines':
        return mockMachines
      case '/dashboard/metrics':
        return {
          total_snapshots: 15,
          snapshots_today: 2,
          snapshots_this_week: 8,
          total_files: 12470,
          total_packages: 1560,
          storage_used: 1024 * 1024 * 500, // 500MB
          sync_health: 95
        }
      default:
        return {}
    }
  }

  // Status and health
  async getStatus(): Promise<Status> {
    return this.request('/status')
  }

  // Activity events
  async getActivity(limit = 10): Promise<ActivityEvent[]> {
    return this.request(`/activity?limit=${limit}`)
  }

  // Snapshots
  async getSnapshots(): Promise<Snapshot[]> {
    return this.request('/snapshots')
  }

  async getSnapshot(id: string): Promise<Snapshot> {
    return this.request(`/snapshots/${id}`)
  }

  async createSnapshot(message?: string): Promise<Snapshot> {
    return this.request('/snapshots', {
      method: 'POST',
      body: JSON.stringify({ message }),
    })
  }

  async deleteSnapshot(id: string): Promise<void> {
    return this.request(`/snapshots/${id}`, {
      method: 'DELETE',
    })
  }

  // Machines
  async getMachines(): Promise<Machine[]> {
    return this.request('/machines')
  }

  async getMachine(id: string): Promise<Machine> {
    return this.request(`/machines/${id}`)
  }

  // Packages
  async getPackages(snapshotId?: string): Promise<Package[]> {
    const endpoint = snapshotId ? `/snapshots/${snapshotId}/packages` : '/packages'
    return this.request(endpoint)
  }

  // Files
  async getFiles(snapshotId: string, path?: string): Promise<FileEntry[]> {
    const endpoint = path ? `/snapshots/${snapshotId}/files?path=${encodeURIComponent(path)}` : `/snapshots/${snapshotId}/files`
    return this.request(endpoint)
  }

  // Vault
  async getVaultEntries(snapshotId?: string): Promise<VaultEntry[]> {
    const endpoint = snapshotId ? `/snapshots/${snapshotId}/vault` : '/vault'
    return this.request(endpoint)
  }

  async unlockVault(password: string): Promise<void> {
    return this.request('/vault/unlock', {
      method: 'POST',
      body: JSON.stringify({ password }),
    })
  }

  async lockVault(): Promise<void> {
    return this.request('/vault/lock', {
      method: 'POST',
    })
  }

  // Sync
  async triggerSync(): Promise<void> {
    return this.request('/sync', {
      method: 'POST',
    })
  }

  // Dashboard
  async getDashboardMetrics(): Promise<DashboardMetrics> {
    return this.request('/dashboard/metrics')
  }

  async getChartData(timeRange: string): Promise<ChartData[]> {
    return this.request(`/dashboard/chart-data?range=${timeRange}`)
  }
}

export const udsClient = new UdsClient()