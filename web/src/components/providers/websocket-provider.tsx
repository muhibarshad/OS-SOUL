"use client"

import { createContext, useContext, ReactNode } from 'react'
import { useWebSocket, WebSocketState } from '@/lib/websocket'

interface WebSocketContextType extends WebSocketState {
  sendMessage: (message: any) => void
  connect: () => void
  disconnect: () => void
}

const WebSocketContext = createContext<WebSocketContextType | null>(null)

interface WebSocketProviderProps {
  children: ReactNode
}

export function WebSocketProvider({ children }: WebSocketProviderProps) {
  const websocketState = useWebSocket()

  return (
    <WebSocketContext.Provider value={websocketState}>
      {children}
    </WebSocketContext.Provider>
  )
}

export function useWebSocketContext() {
  const context = useContext(WebSocketContext)
  if (!context) {
    throw new Error('useWebSocketContext must be used within a WebSocketProvider')
  }
  return context
}

// Hook for components that only need connection status
export function useConnectionStatus() {
  const { connected, connecting, reconnecting, connectionCount } = useWebSocketContext()
  
  return {
    connected,
    connecting,
    reconnecting,
    connectionCount,
    status: connected ? 'connected' : connecting ? 'connecting' : reconnecting ? 'reconnecting' : 'disconnected'
  }
}

// Hook for components that need to send messages
export function useWebSocketSender() {
  const { sendMessage, connected } = useWebSocketContext()
  
  return {
    sendMessage,
    canSend: connected
  }
}
