'use client'

export interface WebSocketMessage {
  type: 'sync_started' | 'sync_progress' | 'sync_completed' | 
        'snapshot_created' | 'snapshot_progress' | 'snapshot_completed' |
        'package_installed' | 'package_removed' | 'error' | 'file_changed' |
        'restore_started' | 'restore_progress' | 'restore_completed' |
        'connection_status' | 'system_status';
  data: any;
  timestamp: string;
}

export interface WebSocketState {
  connected: boolean;
  connecting: boolean;
  reconnecting: boolean;
  messages: WebSocketMessage[];
  lastMessage: WebSocketMessage | null;
  connectionCount: number;
}

export function useWebSocket() {
  const [state, setState] = useState<WebSocketState>({
    connected: false,
    connecting: false,
    reconnecting: false,
    messages: [],
    lastMessage: null,
    connectionCount: 0
  });

  const wsRef = useRef<WebSocket | null>(null);
  const reconnectTimeoutRef = useRef<NodeJS.Timeout | null>(null);
  const queryClient = useQueryClient();

  const connect = useCallback(() => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      return;
    }

    setState(prev => ({ ...prev, connecting: true, connected: false }));

    try {
      const ws = new WebSocket('ws://localhost:8888/ws');
      wsRef.current = ws;

      ws.onopen = () => {
        console.log('WebSocket connected');
        setState(prev => ({ 
          ...prev, 
          connected: true, 
          connecting: false, 
          reconnecting: false,
          connectionCount: prev.connectionCount + 1
        }));
        
        toast.success('Connected to UDS server');
        
        // Clear any pending reconnection timeout
        if (reconnectTimeoutRef.current) {
          clearTimeout(reconnectTimeoutRef.current);
          reconnectTimeoutRef.current = null;
        }
      };

      ws.onclose = (event) => {
        console.log('WebSocket disconnected', event.code, event.reason);
        setState(prev => ({ 
          ...prev, 
          connected: false, 
          connecting: false 
        }));

        // Only show toast if it wasn't a normal closure
        if (event.code !== 1000) {
          toast.error('Disconnected from UDS server');
          scheduleReconnect();
        }
      };

      ws.onerror = (error) => {
        console.error('WebSocket error:', error);
        toast.error('WebSocket connection error');
        setState(prev => ({ ...prev, connecting: false }));
      };

      ws.onmessage = (event) => {
        try {
          const message: WebSocketMessage = JSON.parse(event.data);
          handleMessage(message);
          
          setState(prev => ({
            ...prev,
            messages: [...prev.messages.slice(-99), message], // Keep last 100 messages
            lastMessage: message
          }));
        } catch (error) {
          console.error('Failed to parse WebSocket message:', error);
        }
      };

    } catch (error) {
      console.error('Failed to create WebSocket connection:', error);
      setState(prev => ({ ...prev, connecting: false }));
      toast.error('Failed to connect to UDS server');
    }
  }, []);

  const disconnect = useCallback(() => {
    if (reconnectTimeoutRef.current) {
      clearTimeout(reconnectTimeoutRef.current);
      reconnectTimeoutRef.current = null;
    }

    if (wsRef.current) {
      wsRef.current.close(1000, 'User disconnected');
      wsRef.current = null;
    }

    setState(prev => ({ 
      ...prev, 
      connected: false, 
      connecting: false, 
      reconnecting: false 
    }));
  }, []);

  const scheduleReconnect = useCallback(() => {
    if (reconnectTimeoutRef.current) {
      return; // Already scheduled
    }

    setState(prev => ({ ...prev, reconnecting: true }));
    
    let delay = 1000; // Start with 1 second
    const maxDelay = 30000; // Max 30 seconds
    const maxRetries = 5;
    
    const attemptReconnect = (retryCount = 0) => {
      if (retryCount >= maxRetries) {
        toast.error('Failed to reconnect after multiple attempts');
        setState(prev => ({ ...prev, reconnecting: false }));
        return;
      }

      reconnectTimeoutRef.current = setTimeout(() => {
        console.log(`WebSocket reconnection attempt ${retryCount + 1}/${maxRetries}`);
        connect();
        
        // Schedule next attempt if this one fails
        if (!wsRef.current || wsRef.current.readyState !== WebSocket.OPEN) {
          delay = Math.min(delay * 2, maxDelay);
          attemptReconnect(retryCount + 1);
        }
      }, delay);
    };

    attemptReconnect();
  }, [connect]);

  const handleMessage = useCallback((message: WebSocketMessage) => {
    console.log('WebSocket message received:', message);

    switch (message.type) {
      case 'sync_started':
        toast.info('Sync started...', {
          description: 'Synchronizing your configuration files...',
          duration: 3000
        });
        // Invalidate status query to show sync in progress
        queryClient.invalidateQueries({ queryKey: ['status'] });
        break;

      case 'sync_progress':
        const progress = message.data.progress || 0;
        toast.loading(`Sync progress: ${progress}%`, {
          id: 'sync-progress',
          duration: Infinity
        });
        break;

      case 'sync_completed':
        toast.dismiss('sync-progress');
        toast.success('Sync completed!', {
          description: `Synced ${message.data.files_synced || 0} files`,
          duration: 5000
        });
        // Invalidate relevant queries
        queryClient.invalidateQueries({ queryKey: ['status'] });
        queryClient.invalidateQueries({ queryKey: ['snapshots'] });
        queryClient.invalidateQueries({ queryKey: ['activity'] });
        break;

      case 'snapshot_started':
        toast.info('Creating snapshot...', {
          description: message.data.description || 'Creating system snapshot',
          duration: 3000
        });
        queryClient.invalidateQueries({ queryKey: ['status'] });
        break;

      case 'snapshot_progress':
        const snapProgress = message.data.progress || 0;
        toast.loading(`Snapshot progress: ${snapProgress}%`, {
          id: 'snapshot-progress',
          duration: Infinity
        });
        break;

      case 'snapshot_created':
        toast.dismiss('snapshot-progress');
        toast.success('Snapshot created!', {
          description: `Snapshot "${message.data.description || 'Untitled'}" is ready`,
          duration: 5000,
          action: {
            label: 'View',
            onClick: () => {
              window.location.href = '/snapshots';
            }
          }
        });
        // Invalidate relevant queries
        queryClient.invalidateQueries({ queryKey: ['status'] });
        queryClient.invalidateQueries({ queryKey: ['snapshots'] });
        queryClient.invalidateQueries({ queryKey: ['activity'] });
        break;

      case 'restore_started':
        toast.info('Restore started...', {
          description: `Restoring from snapshot "${message.data.snapshot_id}"`,
          duration: 3000
        });
        queryClient.invalidateQueries({ queryKey: ['status'] });
        break;

      case 'restore_progress':
        const restoreProgress = message.data.progress || 0;
        toast.loading(`Restore progress: ${restoreProgress}%`, {
          id: 'restore-progress',
          duration: Infinity
        });
        break;

      case 'restore_completed':
        toast.dismiss('restore-progress');
        toast.success('Restore completed!', {
          description: `Successfully restored from snapshot`,
          duration: 5000
        });
        queryClient.invalidateQueries({ queryKey: ['status'] });
        queryClient.invalidateQueries({ queryKey: ['activity'] });
        break;

      case 'package_installed':
        toast.success('Package installed', {
          description: `${message.data.name} ${message.data.version || ''}`,
          duration: 3000
        });
        queryClient.invalidateQueries({ queryKey: ['packages'] });
        break;

      case 'package_removed':
        toast.info('Package removed', {
          description: `${message.data.name}`,
          duration: 3000
        });
        queryClient.invalidateQueries({ queryKey: ['packages'] });
        break;

      case 'file_changed':
        toast.info('File changed', {
          description: `${message.data.path}`,
          duration: 2000
        });
        // If we're on the files page and viewing this file, refresh content
        if (window.location.pathname === '/files') {
          queryClient.invalidateQueries({ queryKey: ['files'] });
        }
        break;

      case 'error':
        toast.error('System error', {
          description: message.data.message || 'An unknown error occurred',
          duration: 5000
        });
        break;

      case 'system_status':
        // Update system status in background
        queryClient.invalidateQueries({ queryKey: ['status'] });
        break;

      default:
        console.log('Unknown WebSocket message type:', message.type);
    }
  }, [queryClient]);

  // Auto-connect on mount
  useEffect(() => {
    connect();
    
    return () => {
      disconnect();
    };
  }, [connect, disconnect]);

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (reconnectTimeoutRef.current) {
        clearTimeout(reconnectTimeoutRef.current);
      }
    };
  }, []);

  const sendMessage = useCallback((message: any) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify(message));
    } else {
      console.warn('WebSocket not connected, cannot send message');
    }
  }, []);
    return () => {
      disconnect()
    }
  }, [])

  return {
    messages,
    isConnected,
    error,
    sendMessage,
    clearMessages,
    reconnect: connect,
    disconnect
  }
}