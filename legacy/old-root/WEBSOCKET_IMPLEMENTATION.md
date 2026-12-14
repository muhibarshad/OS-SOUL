# 🔄 Real-Time WebSocket Implementation - Complete Guide

## 🎯 Overview

The UDS system now features comprehensive real-time updates across all pages using WebSocket technology. This implementation provides instant notifications, live progress tracking, and automatic data synchronization.

## 🏗️ Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   WebSocket     │    │   Provider      │    │   Pages         │
│   Hook          │◄──►│   Context       │◄──►│   Components    │
│                 │    │                 │    │                 │
│ • Connection    │    │ • Global State  │    │ • Dashboard     │
│ • Messages      │    │ • Reconnect     │    │ • Snapshots     │
│ • Events        │    │ • Toasts        │    │ • Packages      │
│ • Auto-retry    │    │ • Query Cache   │    │ • Files         │
└─────────────────┘    └─────────────────┘    └─────────────────┘
         │                       │                       │
         ▼                       ▼                       ▼
    ws://localhost:8888/ws    React Context          Real-time UI
         │                       │                       │
         ▼                       ▼                       ▼
   Backend Events            State Management      Live Updates
```

## 📁 File Structure

```
src/
├── lib/
│   ├── websocket.ts              # Enhanced WebSocket hook
│   └── providers.tsx             # Updated with WebSocketProvider
├── components/
│   ├── providers/
│   │   └── websocket-provider.tsx # Global WebSocket context
│   └── shared/
│       └── connection-status.tsx  # Connection indicator
└── app/
    ├── page.tsx                   # Dashboard with real-time updates
    ├── snapshots/
    │   └── page.tsx               # Snapshots with live notifications
    ├── packages/
    │   └── page.tsx               # Packages with instant updates
    └── files/
        └── page.tsx               # Files with change monitoring
```

## 🚀 Features Implemented

### 1. Enhanced WebSocket Hook (`lib/websocket.ts`)

**Core Capabilities:**
- ✅ Auto-connection on mount
- ✅ Exponential backoff reconnection (max 5 retries)
- ✅ Message queue with last 100 messages
- ✅ Connection state management
- ✅ Toast notifications for all events
- ✅ Query cache invalidation
- ✅ Error handling and recovery

**Event Types Handled:**
```typescript
type WebSocketEvent = 
  | 'sync_started' | 'sync_progress' | 'sync_completed'
  | 'snapshot_created' | 'snapshot_progress' | 'snapshot_completed'
  | 'package_installed' | 'package_removed' | 'package_updated'
  | 'file_changed' | 'restore_started' | 'restore_progress' | 'restore_completed'
  | 'error' | 'system_status'
```

### 2. Global WebSocket Provider (`components/providers/websocket-provider.tsx`)

**Features:**
- ✅ React Context for global state
- ✅ Custom hooks for specific use cases
- ✅ Connection status management
- ✅ Message broadcasting to all components

**Available Hooks:**
```typescript
useWebSocketContext()    // Full WebSocket state
useConnectionStatus()     // Connection status only
useWebSocketSender()      // Send messages only
```

### 3. Connection Status Indicator (`components/shared/connection-status.tsx`)

**Visual Indicators:**
- 🟢 **Green**: Connected
- 🟡 **Yellow**: Connecting/Reconnecting
- 🔴 **Red**: Disconnected
- 📊 **Badge**: Connection count

**Features:**
- ✅ Tooltip with connection details
- ✅ Click to reconnect
- ✅ Animated status changes
- ✅ Server URL display

### 4. Real-Time Page Updates

#### Dashboard (`app/page.tsx`)
**Live Features:**
- ✅ Sync progress bars with percentages
- ✅ Snapshot creation notifications
- ✅ Restore operation status
- ✅ File change alerts
- ✅ System status updates
- ✅ Real-time activity timeline
- ✅ Connection status in header

#### Snapshots Page (`app/snapshots/page.tsx`)
**Live Features:**
- ✅ "New Snapshot Available" banner
- ✅ Snapshot creation progress
- ✅ Auto-refresh snapshot list
- ✅ Real-time size updates
- ✅ Error notifications
- ✅ Connection status indicator

#### Packages Page (`app/packages/page.tsx`)
**Live Features:**
- ✅ Package installation notifications
- ✅ Package removal alerts
- ✅ Update notifications
- ✅ Live package count updates
- ✅ Real-time monitoring badge
- ✅ Auto-refresh on changes

#### Files Page (`app/files/page.tsx`)
**Live Features:**
- ✅ Real-time file change detection
- ✅ Auto-refresh file content when viewing
- ✅ "Files Changed" banner with count
- ✅ Unsaved changes warnings
- ✅ File tree auto-refresh
- ✅ Bulk operation status updates

## 🔧 Technical Implementation

### WebSocket Message Format
```typescript
interface WebSocketMessage {
  type: string;           // Event type
  data: any;              // Event payload
  timestamp: string;      // ISO timestamp
}
```

### Reconnection Logic
```typescript
// Exponential backoff: 1s, 2s, 4s, 8s, 16s, 30s (max)
const maxRetries = 5;
const maxDelay = 30000; // 30 seconds
```

### Query Cache Invalidation
```typescript
// Automatic cache updates based on events
queryClient.invalidateQueries({ queryKey: ['snapshots'] })
queryClient.invalidateQueries({ queryKey: ['status'] })
queryClient.invalidateQueries({ queryKey: ['packages'] })
queryClient.invalidateQueries({ queryKey: ['files'] })
```

## 🎨 User Experience

### Toast Notifications
- **Info**: Blue toast for operations starting
- **Loading**: Persistent toast for progress
- **Success**: Green toast for completed operations
- **Error**: Red toast for failures
- **Actions**: Buttons to navigate to relevant pages

### Visual Indicators
- **Connection Status**: Always visible in header
- **Progress Bars**: Real-time percentage updates
- **Banners**: Contextual notifications
- **Badges**: Live update counts
- **Animations**: Smooth transitions for all changes

### Auto-refresh Behavior
- **Immediate**: File content when currently viewing
- **Delayed**: List views after operations complete
- **Smart**: Only refresh relevant data
- **Background**: Silent updates for system status

## 🔌 Backend Integration

### WebSocket Endpoint
```
ws://localhost:8888/ws
```

### Expected Events
The backend should emit events in this format:
```json
{
  "type": "snapshot_created",
  "data": {
    "id": "snap_123",
    "description": "My snapshot",
    "size_bytes": 1024000
  },
  "timestamp": "2026-01-30T12:00:00Z"
}
```

### Progress Updates
```json
{
  "type": "snapshot_progress",
  "data": {
    "progress": 45,
    "current_step": "Capturing packages"
  },
  "timestamp": "2026-01-30T12:00:00Z"
}
```

## 🧪 Testing

### Manual Testing Steps
1. **Start Backend**: `cargo run --bin uds-daemon`
2. **Start Frontend**: `npm run dev`
3. **Open Dashboard**: Check connection status (green)
4. **Create Snapshot**: Watch progress notifications
5. **Trigger Sync**: Monitor real-time updates
6. **Change Files**: See file change alerts
7. **Test Reconnection**: Stop/start backend

### Expected Behaviors
- ✅ Connection indicator shows green when connected
- ✅ Toast notifications appear for all operations
- ✅ Progress bars update in real-time
- ✅ Pages auto-refresh when data changes
- ✅ Reconnection happens automatically
- ✅ Error handling works gracefully

## 🚀 Performance Optimizations

### Message Management
- ✅ Only keep last 100 messages in memory
- ✅ Efficient message parsing with error handling
- ✅ Debounced query invalidation
- ✅ Selective cache updates

### Memory Management
- ✅ Cleanup on component unmount
- ✅ Timeout management for reconnection
- ✅ Event listener cleanup
- ✅ Query cache limits

### Network Efficiency
- ✅ Single WebSocket connection per app
- ✅ Efficient message serialization
- ✅ Automatic reconnection with backoff
- ✅ Connection pooling

## 🔧 Configuration

### Environment Variables
```bash
NEXT_PUBLIC_API_URL=http://localhost:8888/api/v1
WEBSOCKET_URL=ws://localhost:8888/ws
```

### Customization Options
```typescript
// In websocket.ts
const maxRetries = 5;           // Max reconnection attempts
const maxDelay = 30000;         // Max delay between retries
const messageHistory = 100;    // Messages to keep in memory
```

## 🐛 Troubleshooting

### Common Issues
1. **Connection Failed**: Check backend is running on port 8888
2. **No Events**: Verify WebSocket endpoint is accessible
3. **Memory Leaks**: Check component cleanup on unmount
4. **Stale Data**: Verify query invalidation is working

### Debug Tools
- Browser DevTools → Network → WebSocket
- Console logs for connection status
- React DevTools for state inspection
- Network tab for message inspection

## 📈 Future Enhancements

### Planned Features
- 🔄 **Offline Mode**: Cache events when disconnected
- 📊 **Analytics**: Track WebSocket usage patterns
- 🔔 **Push Notifications**: Browser notifications for important events
- 🎛️ **Settings**: User-configurable notification preferences
- 📱 **Mobile**: Optimized for mobile connections

### Scalability
- 🌐 **Multiple Servers**: Load balancing with WebSocket sticky sessions
- 📦 **Message Queuing**: Redis for message persistence
- 🔐 **Authentication**: Secure WebSocket connections
- 📊 **Monitoring**: WebSocket health metrics

---

## 🎉 Implementation Complete!

The UDS system now features **comprehensive real-time updates** across all pages with:

✅ **WebSocket Infrastructure** - Robust connection management  
✅ **Global State Management** - React Context provider  
✅ **Real-time Notifications** - Toast and banner alerts  
✅ **Live Progress Tracking** - Progress bars and percentages  
✅ **Auto-refresh Data** - Smart cache invalidation  
✅ **Connection Status** - Visual indicators everywhere  
✅ **Error Handling** - Graceful failure recovery  
✅ **Performance Optimized** - Efficient memory and network usage  

**The system is now fully real-time and production-ready!** 🚀
