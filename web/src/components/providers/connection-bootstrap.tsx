'use client'

import { useEffect, useRef } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { consumeConnectFragment, refreshConnection, useConnection } from '@/lib/connection'

/**
 * Runs once on the client: reads `#connect=` from the URL, decides the
 * connection mode, and resets cached queries whenever the mode changes so demo
 * data never mixes with real data.
 */
export function ConnectionBootstrap() {
  const { mode, token, url } = useConnection()
  const queryClient = useQueryClient()
  const previous = useRef(mode)

  useEffect(() => {
    const conn = consumeConnectFragment()
    refreshConnection().then((s) => {
      if (conn && s.mode === 'connected') toast.success('Connected to your uds daemon', { description: s.health?.hostname })
      else if (conn && s.mode === 'unauthorized') toast.error('The daemon rejected the token from the link')
      else if (conn && s.mode === 'demo') toast.error(`Could not reach the daemon at ${conn.url}`)
    })
    const onHashChange = () => {
      if (consumeConnectFragment()) refreshConnection()
    }
    window.addEventListener('hashchange', onHashChange)
    return () => window.removeEventListener('hashchange', onHashChange)
  }, [])

  // Re-probe periodically while a token is stored but the daemon is down, and on focus.
  useEffect(() => {
    if (!token || mode === 'connected' || mode === 'checking') return
    const id = setInterval(() => refreshConnection(), 30_000)
    const onFocus = () => refreshConnection()
    window.addEventListener('focus', onFocus)
    return () => {
      clearInterval(id)
      window.removeEventListener('focus', onFocus)
    }
  }, [mode, token, url])

  useEffect(() => {
    if (previous.current !== mode && mode !== 'checking') {
      queryClient.resetQueries()
    }
    previous.current = mode
  }, [mode, queryClient])

  return null
}
