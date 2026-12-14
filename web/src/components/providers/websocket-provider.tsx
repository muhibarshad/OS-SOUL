'use client'

import { createContext, useContext, type ReactNode } from 'react'
import { useWebSocket, type UseWebSocketResult } from '@/lib/websocket'

const WebSocketContext = createContext<UseWebSocketResult | null>(null)

export function WebSocketProvider({ children }: { children: ReactNode }) {
  const value = useWebSocket()
  return <WebSocketContext.Provider value={value}>{children}</WebSocketContext.Provider>
}

export function useWebSocketContext(): UseWebSocketResult {
  const context = useContext(WebSocketContext)
  if (!context) {
    throw new Error('useWebSocketContext must be used within a WebSocketProvider')
  }
  return context
}

export type LiveStatus = 'connected' | 'connecting' | 'reconnecting' | 'disconnected' | 'demo' | 'unauthorized' | 'checking'

/** Connection status for badges: combines the daemon mode with the socket state. */
export function useConnectionStatus() {
  const { connected, connecting, reconnecting, connectionCount, mode, reconnect } = useWebSocketContext()
  let status: LiveStatus
  if (mode === 'demo' || mode === 'unauthorized' || mode === 'checking') status = mode
  else if (connected) status = 'connected'
  else if (reconnecting) status = 'reconnecting'
  else if (connecting) status = 'connecting'
  else status = 'disconnected'
  return { connected, isConnected: connected, connecting, reconnecting, connectionCount, mode, status, reconnect }
}
