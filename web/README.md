# UDS Web Dashboard

A modern Next.js dashboard for the Universal Development Setup (UDS) system with real-time updates and beautiful animations.

## 🚀 Features

- **Modern Stack**: Next.js 14, TypeScript, Tailwind CSS
- **UI Components**: shadcn/ui component library
- **State Management**: Zustand for client state
- **Data Fetching**: TanStack Query (React Query) with 5-second polling
- **Real-time Updates**: WebSocket integration with live notifications
- **Animations**: Framer Motion for smooth transitions
- **Dark Mode**: Full theme support with next-themes
- **Charts**: Recharts for data visualization
- **Notifications**: Sonner for toast notifications

## 📊 Dashboard Features

### System Status Card
- **Machine Information**: Current hostname and system details
- **Sync Status**: Real-time sync status with color indicators
  - 🟢 Green: Synced/Idle
  - 🟡 Yellow: Syncing (with progress bar)
  - 🔴 Red: Errors/Conflicts
- **Live Metrics**: Total snapshots and tracked files
- **Vault Status**: Locked/Unlocked indicator
- **WebSocket Connection**: Live connection status

### Activity Timeline
- **Recent Events**: Last 10 sync/capture operations
- **Event Types**: 
  - 📷 Capture (blue)
  - ⬇️ Restore (green) 
  - ⬆️ Push (purple)
  - ⬇️ Pull (orange)
  - 🔄 Sync (cyan)
- **Event Details**: Timestamp, duration, and status
- **Interactive**: Click to view snapshot details
- **Real-time Updates**: New events appear automatically

### Quick Actions
- **Capture Snapshot**: One-click snapshot creation
- **Sync Now**: Trigger immediate synchronization
- **View Snapshots**: Navigate to snapshot browser
- **Open Vault**: Access secure storage
- **Loading States**: Visual feedback during operations
- **Quick Stats**: Today and weekly snapshot counts

### Real-time Features
- **WebSocket Integration**: Live updates from backend
- **Toast Notifications**: Instant feedback for all operations
- **Progress Indicators**: Real-time sync progress
- **Auto-refresh**: Data updates every 5 seconds
- **Smooth Animations**: Framer Motion transitions

## 🎨 UI/UX Features

### Responsive Design
- **3-Column Layout**: Desktop optimized
- **Mobile Friendly**: Stacks vertically on smaller screens
- **Smooth Animations**: Staggered loading animations
- **Hover Effects**: Interactive micro-animations

### Visual Indicators
- **Status Colors**: Consistent color coding throughout
- **Progress Bars**: Real-time operation progress
- **Loading Skeletons**: Smooth loading states
- **Icon System**: Lucide React icons with semantic meaning

### Accessibility
- **Keyboard Navigation**: Full keyboard support
- **Screen Reader**: Proper ARIA labels
- **Color Contrast**: WCAG compliant colors
- **Focus Management**: Clear focus indicators

## 🛠 Technical Implementation

### Data Flow
```typescript
// Real-time status polling
const { data: status } = useQuery({
  queryKey: ['status'],
  queryFn: () => api.getStatus(),
  refetchInterval: 5000, // Poll every 5s
});

// WebSocket event handling
useEffect(() => {
  const latestMessage = messages[messages.length - 1]
  switch (latestMessage.type) {
    case 'sync_progress':
      queryClient.invalidateQueries({ queryKey: ['status'] })
      break
    // ... handle other events
  }
}, [messages])
```

### Animation System
```typescript
// Staggered card animations
<motion.div
  initial={{ opacity: 0, y: 20 }}
  animate={{ opacity: 1, y: 0 }}
  transition={{ duration: 0.5, delay: index * 0.1 }}
>
```

### Component Architecture
- **Atomic Design**: Reusable UI components
- **Custom Hooks**: Centralized data fetching
- **Type Safety**: Full TypeScript coverage
- **Error Boundaries**: Graceful error handling

## 📱 Project Structure

```
web/src/
├── app/
│   └── page.tsx                    # Main dashboard page
├── components/
│   ├── dashboard/
│   │   ├── system-status-card.tsx  # System status widget
│   │   ├── activity-timeline.tsx   # Recent activity feed
│   │   └── quick-actions-card.tsx  # Action buttons
│   ├── shared/
│   │   ├── status-badge.tsx        # Status indicators
│   │   ├── theme-toggle.tsx        # Dark mode toggle
│   │   └── loading-spinner.tsx     # Loading states
│   └── ui/                         # shadcn/ui components
├── hooks/
│   └── use-api.ts                  # Data fetching hooks
├── lib/
│   ├── api.ts                      # API client
│   ├── websocket.ts                # WebSocket client
│   └── store.ts                    # Zustand store
└── types/
    └── index.ts                    # TypeScript definitions
```

## 🔧 API Integration

### Status Endpoint
```typescript
interface Status {
  hostname: string
  sync_status: 'idle' | 'syncing' | 'error' | 'conflicts'
  sync_progress?: number
  last_sync: string | null
  total_snapshots: number
  total_files: number
  vault_status: 'locked' | 'unlocked'
}
```

### Activity Endpoint
```typescript
interface ActivityEvent {
  id: string
  type: 'capture' | 'restore' | 'push' | 'pull' | 'sync'
  timestamp: string
  duration: number
  status: 'completed' | 'failed' | 'in_progress'
  message?: string
  snapshot_id?: string
}
```

### WebSocket Events
```typescript
interface WebSocketEvent {
  type: 'snapshot_started' | 'snapshot_completed' | 'sync_progress'
  data: any
  timestamp: string
}
```

## 🚀 Development

```bash
# Install dependencies
npm install

# Start development server
npm run dev

# Build for production
npm run build
```

## 🌐 Environment Variables

```env
NEXT_PUBLIC_API_URL=http://localhost:8888/api/v1
NEXT_PUBLIC_WS_URL=ws://localhost:8888/ws
NODE_ENV=development
```

## 📊 Performance Features

- **Optimistic Updates**: Immediate UI feedback
- **Smart Polling**: Efficient data fetching
- **Memoization**: Optimized re-renders
- **Code Splitting**: Lazy-loaded components
- **Bundle Optimization**: Tree-shaking and minification

The dashboard provides a comprehensive, real-time view of your UDS system with beautiful animations and intuitive interactions.