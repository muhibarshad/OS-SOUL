import { Status, Snapshot, Machine, Package, DashboardMetrics, ActivityEvent, PackageStats, PackageDetail } from '@/types'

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
        return this.getMockData(endpoint, options) as T
      }
      throw error
    }
  }

  private getMockData(endpoint: string): unknown {
    // Enhanced mock data for development
    const mockStatus: Status = {
      version: '0.1.0',
      uptime: 3600,
      last_sync: new Date(Date.now() - 1000 * 60 * 15).toISOString(),
      sync_status: 'idle',
      total_snapshots: 15,
      hostname: 'dev-laptop',
      vault_status: 'locked',
      total_files: 12470,
      sync_progress: undefined
    }

    const mockSnapshots: Snapshot[] = [
      {
        id: 'snap_abc123def456',
        timestamp: new Date().toISOString(),
        message: 'Daily backup before major update',
        machine_id: 'dev-machine',
        machine_name: 'dev-laptop',
        size: 1024 * 1024 * 50,
        file_count: 1247,
        package_count: 156,
        status: 'completed',
        sync_status: 'synced',
        git_commit: 'a1b2c3d4e5f6',
        tags: ['daily', 'backup', 'stable'],
        packages_by_manager: {
          npm: 45,
          pip: 32,
          cargo: 12,
          brew: 67
        },
        top_changed_files: [
          'package.json',
          'Cargo.toml',
          'requirements.txt',
          '.env.local',
          'config/database.yml'
        ],
        diff_summary: {
          added_packages: 3,
          removed_packages: 1,
          modified_files: 12
        }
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
        snapshot_id: 'snap_abc123def456'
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

    // Handle different endpoints
    if (endpoint === '/status') return mockStatus
    if (endpoint === '/snapshots') return mockSnapshots
    if (endpoint === '/activity') return mockActivity
    if (endpoint === '/machines') return mockMachines
    if (endpoint.includes('/packages/stats')) {
      return this.getMockPackageStats()
    }
    if (endpoint === '/packages' || (endpoint.includes('/snapshots/') && endpoint.includes('/packages'))) {
      return this.getMockPackages()
    }

    return {}
  }

  private getMockPackages(): Package[] {
    return [
      {
        name: 'react',
        version: '18.2.0',
        manager: 'npm',
        installed_at: new Date().toISOString(),
        snapshot_id: 'snap_abc123def456',
        description: 'A JavaScript library for building user interfaces',
        size: 2048576,
        installation_type: 'manual',
        dependencies: ['loose-envify', 'js-tokens'],
        homepage: 'https://reactjs.org/',
        license: 'MIT'
      },
      {
        name: 'python3',
        version: '3.11.2',
        manager: 'apt',
        installed_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 30).toISOString(),
        snapshot_id: 'snap_abc123def456',
        description: 'Interactive high-level object-oriented language',
        size: 52428800,
        installation_type: 'manual',
        architecture: 'amd64'
      }
    ]
  }

  private getMockPackageStats(): PackageStats {
    return {
      total_packages: 1247,
      by_manager: {
        npm: 156,
        apt: 892,
        pip: 89,
        snap: 12,
        flatpak: 8,
        cargo: 67,
        gem: 23
      },
      most_common: [
        { name: 'python3', count: 15, managers: ['apt'] },
        { name: 'git', count: 15, managers: ['apt'] },
        { name: 'curl', count: 14, managers: ['apt'] }
      ],
      growth_over_time: [
        { date: '2024-01-01', count: 1100, manager: 'total' },
        { date: '2024-01-15', count: 1150, manager: 'total' },
        { date: '2024-02-01', count: 1200, manager: 'total' }
      ]
    }
  }

  private getMockPackageDetail(): PackageDetail {
    return {
      name: 'react',
      version: '18.2.0',
      manager: 'npm',
      installed_at: new Date().toISOString(),
      snapshot_id: 'snap_abc123def456',
      description: 'A JavaScript library for building user interfaces',
      size: 2048576,
      installation_type: 'manual',
      dependencies: ['loose-envify', 'js-tokens'],
      homepage: 'https://reactjs.org/',
      license: 'MIT',
      version_history: [
        {
          version: '18.2.0',
          snapshot_id: 'snap_abc123def456',
          timestamp: new Date().toISOString()
        }
      ],
      reverse_dependencies: ['react-dom', 'react-router'],
      external_links: {
        homepage: 'https://reactjs.org/',
        repository: 'https://github.com/facebook/react',
        documentation: 'https://reactjs.org/docs',
        package_site: 'https://www.npmjs.com/package/react'
      }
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
  async getSnapshots(filters?: { machine?: string; tags?: string[]; dateFrom?: string; dateTo?: string }): Promise<Snapshot[]> {
    let endpoint = '/snapshots'
    if (filters) {
      const params = new URLSearchParams()
      if (filters.machine) params.append('machine', filters.machine)
      if (filters.tags?.length) params.append('tags', filters.tags.join(','))
      if (filters.dateFrom) params.append('date_from', filters.dateFrom)
      if (filters.dateTo) params.append('date_to', filters.dateTo)
      if (params.toString()) endpoint += '?' + params.toString()
    }
    return this.request(endpoint)
  }

  async createSnapshot(message?: string, tags?: string[]): Promise<Snapshot> {
    return this.request('/snapshots', {
      method: 'POST',
      body: JSON.stringify({ message, tags }),
    })
  }

  async triggerSync(): Promise<void> {
    return this.request('/sync', {
      method: 'POST',
    })
  }

  // Machines
  async getMachines(): Promise<Machine[]> {
    return this.request('/machines')
  }

  // Packages
  async getPackages(snapshotId?: string, filters?: { manager?: string; search?: string }): Promise<Package[]> {
    let endpoint = snapshotId ? `/snapshots/${snapshotId}/packages` : '/packages'
    if (filters) {
      const params = new URLSearchParams()
      if (filters.manager) params.append('manager', filters.manager)
      if (filters.search) params.append('search', filters.search)
      if (params.toString()) endpoint += '?' + params.toString()
    }
    return this.request(endpoint)
  }

  async getPackageDetail(packageName: string, manager: string): Promise<PackageDetail> {
    return this.request(`/packages/${manager}/${encodeURIComponent(packageName)}`)
  }

  async getPackageStats(): Promise<PackageStats> {
    return this.request('/packages/stats')
  }

  async installPackage(packageName: string, manager: string, version?: string): Promise<void> {
    return this.request('/packages/install', {
      method: 'POST',
      body: JSON.stringify({ name: packageName, manager, version }),
    })
  }

  async removePackageTracking(packageName: string, manager: string): Promise<void> {
    return this.request('/packages/untrack', {
      method: 'POST',
      body: JSON.stringify({ name: packageName, manager }),
    })
  }

  async pinPackageVersion(packageName: string, manager: string, pin: boolean): Promise<void> {
    return this.request('/packages/pin', {
      method: 'POST',
      body: JSON.stringify({ name: packageName, manager, pin }),
    })
  }

  async exportPackages(format: 'json' | 'shell', manager?: string): Promise<Blob> {
    const params = new URLSearchParams({ format })
    if (manager) params.append('manager', manager)
    
    // In development, generate mock export data
    if (process.env.NODE_ENV === 'development') {
      const packages = await this.getPackages(undefined, { manager })
      let content: string
      
      if (format === 'json') {
        content = JSON.stringify(packages, null, 2)
      } else {
        content = this.generateMockShellScript(packages, manager)
      }
      
      return new Blob([content], { 
        type: format === 'json' ? 'application/json' : 'text/plain' 
      })
    }
    
    const response = await fetch(`${this.baseUrl}/packages/export?${params.toString()}`)
    return response.blob()
  }

  private generateMockShellScript(packages: Package[], manager?: string): string {
    let script = '#!/bin/bash\n\n'
    script += '# Package installation script generated by UDS\n'
    script += `# Generated on ${new Date().toISOString()}\n\n`
    
    const filteredPackages = manager 
      ? packages.filter((pkg: Package) => pkg.manager === manager)
      : packages

    script += `# Found ${filteredPackages.length} packages\n`
    filteredPackages.forEach((pkg: Package) => {
      script += `# ${pkg.name} v${pkg.version} (${pkg.manager})\n`
    })

    return script
  }

  // Dashboard
  async getDashboardMetrics(): Promise<DashboardMetrics> {
    return this.request('/dashboard/metrics')
  }
}

export const udsClient = new UdsClient()