'use client'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { useAppStore } from '@/lib/store'
import { 
  LayoutDashboard, 
  Camera, 
  Package, 
  FileText, 
  Monitor, 
  Shield, 
  Settings
} from 'lucide-react'
import Link from 'next/link'
import { usePathname } from 'next/navigation'

const navigation = [
  {
    name: 'Dashboard',
    href: '/',
    icon: LayoutDashboard,
  },
  {
    name: 'Snapshots',
    href: '/snapshots',
    icon: Camera,
  },
  {
    name: 'Packages',
    href: '/packages',
    icon: Package,
  },
  {
    name: 'Files',
    href: '/files',
    icon: FileText,
  },
  {
    name: 'Machines',
    href: '/machines',
    icon: Monitor,
  },
  {
    name: 'Vault',
    href: '/vault',
    icon: Shield,
  },
  {
    name: 'Settings',
    href: '/settings',
    icon: Settings,
  },
]

export function Sidebar() {
  const { sidebarOpen } = useAppStore()
  const pathname = usePathname()

  return (
    <div className={cn(
      'fixed inset-y-0 left-0 z-50 w-64 bg-background border-r transition-transform duration-200 ease-in-out',
      sidebarOpen ? 'translate-x-0' : '-translate-x-full'
    )}>
      <div className="flex h-full flex-col">
        <div className="flex h-16 items-center border-b px-6">
          <h1 className="text-xl font-bold">OS Soul</h1>
          <span className="ml-2 text-xs text-muted-foreground">uds</span>
        </div>
        
        <nav className="flex-1 space-y-1 p-4">
          {navigation.map((item) => {
            const Icon = item.icon
            const isActive = item.href === '/' ? pathname === '/' : pathname.startsWith(item.href)
            
            return (
              <Link key={item.name} href={item.href}>
                <Button
                  variant={isActive ? 'secondary' : 'ghost'}
                  className="w-full justify-start"
                >
                  <Icon className="mr-3 h-4 w-4" />
                  {item.name}
                </Button>
              </Link>
            )
          })}
        </nav>
      </div>
    </div>
  )
}