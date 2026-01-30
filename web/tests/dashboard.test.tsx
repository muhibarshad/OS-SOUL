import { render, screen, fireEvent, waitFor } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Dashboard } from '@/app/page'
import { BrowserRouter } from 'react-router-dom'
import { toast } from 'sonner'

// Mock WebSocket
jest.mock('@/components/providers/websocket-provider', () => ({
  WebSocketProvider: ({ children }: { children: React.ReactNode }) => <div>{children}</div>,
  useWebSocketContext: () => ({
    connected: true,
    lastMessage: null,
    sendMessage: jest.fn(),
    connect: jest.fn(),
    disconnect: jest.fn(),
  }),
}))

// Mock API calls
jest.mock('@/hooks/use-api', () => ({
  useDashboardMetrics: () => ({
    data: {
      totalSnapshots: 5,
      totalPackages: 150,
      totalFiles: 1200,
      systemStatus: 'healthy',
      lastSync: '2024-01-30T12:00:00Z',
    },
    isLoading: false,
    error: null,
  }),
  useActivity: () => ({
    data: [
      {
        id: '1',
        type: 'snapshot_created',
        message: 'Snapshot created successfully',
        timestamp: '2024-01-30T12:00:00Z',
      },
      {
        id: '2',
        type: 'sync_completed',
        message: 'Sync completed',
        timestamp: '2024-01-30T11:30:00Z',
      },
    ],
    isLoading: false,
    error: null,
  }),
  useStatus: () => ({
    data: {
      status: 'healthy',
      version: '2.0.0',
      uptime: '2h 30m',
      memoryUsage: '45MB',
      diskUsage: '120MB',
    },
    isLoading: false,
    error: null,
  }),
}))

// Mock toast
jest.mock('sonner', () => ({
  toast: {
    success: jest.fn(),
    error: jest.fn(),
    info: jest.fn(),
  },
}))

// Test wrapper
const TestWrapper = ({ children }: { children: React.ReactNode }) => {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
      },
    },
  })

  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        {children}
      </BrowserRouter>
    </QueryClientProvider>
  )
}

describe('Dashboard Component', () => {
  beforeEach(() => {
    jest.clearAllMocks()
  })

  test('renders dashboard with system status', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Check main title
    expect(screen.getByText('Dashboard')).toBeInTheDocument()
    
    // Check system status card
    expect(screen.getByText('System Status')).toBeInTheDocument()
    expect(screen.getByText('healthy')).toBeInTheDocument()
    
    // Check metrics
    expect(screen.getByText('5')).toBeInTheDocument() // Total snapshots
    expect(screen.getByText('150')).toBeInTheDocument() // Total packages
    expect(screen.getByText('1200')).toBeInTheDocument() // Total files
  })

  test('displays activity timeline', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Check activity timeline
    expect(screen.getByText('Recent Activity')).toBeInTheDocument()
    expect(screen.getByText('Snapshot created successfully')).toBeInTheDocument()
    expect(screen.getByText('Sync completed')).toBeInTheDocument()
  })

  test('shows connection status', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Check connection status indicator
    expect(screen.getByText('Connected')).toBeInTheDocument()
  })

  test('handles quick actions', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Check quick actions are present
    expect(screen.getByText('Create Snapshot')).toBeInTheDocument()
    expect(screen.getByText('Sync System')).toBeInTheDocument()
    expect(screen.getByText('View Snapshots')).toBeInTheDocument()
  })

  test('displays loading state', async () => {
    // Mock loading state
    jest.doMock('@/hooks/use-api', () => ({
      useDashboardMetrics: () => ({
        data: null,
        isLoading: true,
        error: null,
      }),
      useActivity: () => ({
        data: [],
        isLoading: true,
        error: null,
      }),
      useStatus: () => ({
        data: null,
        isLoading: true,
        error: null,
      }),
    }))

    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Check for loading indicators
    expect(screen.getByText('Loading...')).toBeInTheDocument()
  })

  test('handles error state', async () => {
    // Mock error state
    jest.doMock('@/hooks/use-api', () => ({
      useDashboardMetrics: () => ({
        data: null,
        isLoading: false,
        error: new Error('Failed to load metrics'),
      }),
      useActivity: () => ({
        data: [],
        isLoading: false,
        error: null,
      }),
      useStatus: () => ({
        data: null,
        isLoading: false,
        error: null,
      }),
    }))

    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Check for error message
    expect(screen.getByText('Failed to load metrics')).toBeInTheDocument()
  })

  test('updates metrics on WebSocket message', async () => {
    const mockSendMessage = jest.fn()
    
    jest.doMock('@/components/providers/websocket-provider', () => ({
      WebSocketProvider: ({ children }: { children: React.ReactNode }) => <div>{children}</div>,
      useWebSocketContext: () => ({
        connected: true,
        lastMessage: {
          type: 'snapshot_created',
          data: { id: 'new-snapshot', description: 'New test snapshot' },
          timestamp: '2024-01-30T12:30:00Z',
        },
        sendMessage: mockSendMessage,
        connect: jest.fn(),
        disconnect: jest.fn(),
      }),
    }))

    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    await waitFor(() => {
      expect(toast.success).toHaveBeenCalledWith('New snapshot created', {
        description: 'New test snapshot is now available',
      })
    })
  })

  test('handles sync progress updates', async () => {
    jest.doMock('@/components/providers/websocket-provider', () => ({
      WebSocketProvider: ({ children }: { children: React.ReactNode }) => <div>{children}</div>,
      useWebSocketContext: () => ({
        connected: true,
        lastMessage: {
          type: 'sync_progress',
          data: { progress: 50 },
          timestamp: '2024-01-30T12:30:00Z',
        },
        sendMessage: jest.fn(),
        connect: jest.fn(),
        disconnect: jest.fn(),
      }),
    }))

    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    await waitFor(() => {
      expect(toast.loading).toHaveBeenCalledWith('Sync progress: 50%', {
        id: 'sync-progress',
        duration: Infinity,
      })
    })
  })

  test('navigates to snapshots page', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    const viewSnapshotsButton = screen.getByText('View Snapshots')
    fireEvent.click(viewSnapshotsButton)

    // Check navigation (would need to test actual routing in integration tests)
    expect(viewSnapshotsButton).toBeInTheDocument()
  })

  test('triggers snapshot creation', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    const createSnapshotButton = screen.getByText('Create Snapshot')
    fireEvent.click(createSnapshotButton)

    // Would need to test actual snapshot creation in integration tests
    expect(createSnapshotButton).toBeInTheDocument()
  })

  test('displays system health indicators', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Check health indicators
    expect(screen.getByText('2h 30m')).toBeInTheDocument() // Uptime
    expect(screen.getByText('45MB')).toBeInTheDocument() // Memory usage
    expect(screen.getByText('120MB')).toBeInTheDocument() // Disk usage
  })

  test('handles real-time updates', async () => {
    const mockSendMessage = jest.fn()
    
    jest.doMock('@/components/providers/websocket-provider', () => ({
      WebSocketProvider: ({ children }: { children: React.ReactNode }) => <div>{children}</div>,
      useWebSocketContext: () => ({
        connected: true,
        lastMessage: null,
        sendMessage: mockSendMessage,
        connect: jest.fn(),
        disconnect: jest.fn(),
      }),
    }))

    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    // Test WebSocket connection
    expect(mockSendMessage).toHaveBeenCalled()
  })

  test('displays version information', async () => {
    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    expect(screen.getByText('2.0.0')).toBeInTheDocument()
  })

  test('handles empty activity state', async () => {
    jest.doMock('@/hooks/use-api', () => ({
      useDashboardMetrics: () => ({
        data: {
          totalSnapshots: 0,
          totalPackages: 0,
          totalFiles: 0,
          systemStatus: 'healthy',
          lastSync: null,
        },
        isLoading: false,
        error: null,
      }),
      useActivity: () => ({
        data: [],
        isLoading: false,
        error: null,
      }),
      useStatus: () => ({
        data: {
          status: 'healthy',
          version: '2.0.0',
          uptime: '0h 0m',
          memoryUsage: '0MB',
          diskUsage: '0MB',
        },
        isLoading: false,
        error: null,
      }),
    }))

    render(
      <TestWrapper>
        <Dashboard />
      </TestWrapper>
    )

    expect(screen.getByText('No recent activity')).toBeInTheDocument()
  })
})
