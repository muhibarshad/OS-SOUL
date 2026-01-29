import { create } from 'zustand'
import { devtools, persist } from 'zustand/middleware'

interface AppState {
  // UI State
  sidebarOpen: boolean
  theme: 'light' | 'dark' | 'system'
  
  // Dashboard State
  selectedTimeRange: string
  refreshInterval: number
  
  // Filters
  selectedMachine: string | null
  selectedStatus: string | null
  
  // Actions
  setSidebarOpen: (open: boolean) => void
  setTheme: (theme: 'light' | 'dark' | 'system') => void
  setSelectedTimeRange: (range: string) => void
  setRefreshInterval: (interval: number) => void
  setSelectedMachine: (machine: string | null) => void
  setSelectedStatus: (status: string | null) => void
}

export const useAppStore = create<AppState>()(
  devtools(
    persist(
      (set) => ({
        // Initial state
        sidebarOpen: true,
        theme: 'system',
        selectedTimeRange: '7d',
        refreshInterval: 30000, // 30 seconds
        selectedMachine: null,
        selectedStatus: null,
        
        // Actions
        setSidebarOpen: (open) => set({ sidebarOpen: open }),
        setTheme: (theme) => set({ theme }),
        setSelectedTimeRange: (range) => set({ selectedTimeRange: range }),
        setRefreshInterval: (interval) => set({ refreshInterval: interval }),
        setSelectedMachine: (machine) => set({ selectedMachine: machine }),
        setSelectedStatus: (status) => set({ selectedStatus: status }),
      }),
      {
        name: 'uds-app-store',
        partialize: (state) => ({
          theme: state.theme,
          sidebarOpen: state.sidebarOpen,
          selectedTimeRange: state.selectedTimeRange,
          refreshInterval: state.refreshInterval,
        }),
      }
    ),
    {
      name: 'uds-app-store',
    }
  )
)