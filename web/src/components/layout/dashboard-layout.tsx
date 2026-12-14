'use client'

import { cn } from '@/lib/utils'
import { useAppStore } from '@/lib/store'
import { Header } from './header'
import { Sidebar } from './sidebar'
import { ConnectionBanner } from './connection-banner'

interface DashboardLayoutProps {
  children: React.ReactNode
}

export function DashboardLayout({ children }: DashboardLayoutProps) {
  const { sidebarOpen } = useAppStore()

  return (
    <div className="min-h-screen bg-background">
      <Sidebar />
      <div className={cn('transition-all duration-200 ease-in-out', sidebarOpen ? 'ml-64' : 'ml-0')}>
        <Header />
        <ConnectionBanner />
        <main className="p-6">{children}</main>
      </div>
    </div>
  )
}
