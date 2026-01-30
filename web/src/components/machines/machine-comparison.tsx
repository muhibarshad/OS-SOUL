'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { useQuery } from '@tanstack/react-query'
import { udsClient } from '@/lib/api'
import { motion } from 'framer-motion'
import { 
  Monitor, 
  Package, 
  HardDrive,
  AlertTriangle,
  CheckCircle,
  Minus,
  Plus,
  Equal,
  Loader2
} from 'lucide-react'
import type { Machine, Package as PackageType } from '@/types'

interface MachineComparisonProps {
  machineIds: string[]
  machines: Machine[]
}

export function MachineComparison({ machineIds, machines }: MachineComparisonProps) {
  const selectedMachines = machines.filter(m => machineIds.includes(m.id))

  const { data: comparisonData, isLoading } = useQuery({
    queryKey: ['machine-comparison', machineIds],
    queryFn: () => udsClient.compareMachines(machineIds),
    enabled: machineIds.length >= 2,
  })

  if (isLoading) {
    return (
      <div className="flex items-center justify-center py-12">
        <Loader2 className="h-8 w-8 animate-spin" />
      </div>
    )
  }

  if (!comparisonData) {
    return (
      <div className="text-center py-12 text-muted-foreground">
        <AlertTriangle className="h-12 w-12 mx-auto mb-4 opacity-50" />
        <p>Unable to load comparison data</p>
      </div>
    )
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3 }}
      className="space-y-6"
    >
      {/* Machine Overview */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
        {selectedMachines.map((machine) => (
          <Card key={machine.id}>
            <CardHeader className="pb-3">
              <div className="flex items-center gap-2">
                <Monitor className="h-5 w-5" />
                <CardTitle className="text-lg">{machine.hostname}</CardTitle>
              </div>
            </CardHeader>
            <CardContent className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-muted-foreground">OS:</span>
                <span>{machine.os} {machine.os_version}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Arch:</span>
                <span>{machine.arch}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Snapshots:</span>
                <span>{machine.snapshot_count}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-muted-foreground">Packages:</span>
                <span>{machine.package_count || 0}</span>
              </div>
            </CardContent>
          </Card>
        ))}
      </div>

      {/* Comparison Details */}
      <Tabs defaultValue="packages" className="space-y-4">
        <TabsList className="grid w-full grid-cols-3">
          <TabsTrigger value="packages">Package Differences</TabsTrigger>
          <TabsTrigger value="system">System Info</TabsTrigger>
          <TabsTrigger value="snapshots">Snapshot Comparison</TabsTrigger>
        </TabsList>

        <TabsContent value="packages" className="space-y-4">
          <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
            {/* Unique to first machine */}
            <Card>
              <CardHeader>
                <CardTitle className="flex items-center gap-2 text-lg">
                  <Plus className="h-5 w-5 text-green-600" />
                  Unique to {selectedMachines[0]?.hostname}
                </CardTitle>
              </CardHeader>
              <CardContent>
                <ScrollArea className="h-64">
                  <div className="space-y-2">
                    {comparisonData.unique_to_first?.map((pkg: PackageType) => (
                      <div key={`${pkg.name}-${pkg.manager}`} className="flex items-center justify-between p-2 border rounded">
                        <div>
                          <p className="font-medium text-sm">{pkg.name}</p>
                          <p className="text-xs text-muted-foreground">v{pkg.version}</p>
                        </div>
                        <Badge variant="outline" className="text-xs">{pkg.manager}</Badge>
                      </div>
                    )) || []}
                    {(!comparisonData.unique_to_first || comparisonData.unique_to_first.length === 0) && (
                      <p className="text-center text-muted-foreground py-4">No unique packages</p>
                    )}
                  </div>
                </ScrollArea>
              </CardContent>
            </Card>

            {/* Common packages */}
            <Card>
              <CardHeader>
                <CardTitle className="flex items-center gap-2 text-lg">
                  <Equal className="h-5 w-5 text-blue-600" />
                  Common Packages
                </CardTitle>
              </CardHeader>
              <CardContent>
                <ScrollArea className="h-64">
                  <div className="space-y-2">
                    {comparisonData.common_packages?.map((pkg: PackageType) => (
                      <div key={`${pkg.name}-${pkg.manager}`} className="flex items-center justify-between p-2 border rounded">
                        <div>
                          <p className="font-medium text-sm">{pkg.name}</p>
                          <p className="text-xs text-muted-foreground">v{pkg.version}</p>
                        </div>
                        <Badge variant="outline" className="text-xs">{pkg.manager}</Badge>
                      </div>
                    )) || []}
                    {(!comparisonData.common_packages || comparisonData.common_packages.length === 0) && (
                      <p className="text-center text-muted-foreground py-4">No common packages</p>
                    )}
                  </div>
                </ScrollArea>
              </CardContent>
            </Card>

            {/* Unique to second machine */}
            <Card>
              <CardHeader>
                <CardTitle className="flex items-center gap-2 text-lg">
                  <Minus className="h-5 w-5 text-red-600" />
                  Unique to {selectedMachines[1]?.hostname}
                </CardTitle>
              </CardHeader>
              <CardContent>
                <ScrollArea className="h-64">
                  <div className="space-y-2">
                    {comparisonData.unique_to_second?.map((pkg: PackageType) => (
                      <div key={`${pkg.name}-${pkg.manager}`} className="flex items-center justify-between p-2 border rounded">
                        <div>
                          <p className="font-medium text-sm">{pkg.name}</p>
                          <p className="text-xs text-muted-foreground">v{pkg.version}</p>
                        </div>
                        <Badge variant="outline" className="text-xs">{pkg.manager}</Badge>
                      </div>
                    )) || []}
                    {(!comparisonData.unique_to_second || comparisonData.unique_to_second.length === 0) && (
                      <p className="text-center text-muted-foreground py-4">No unique packages</p>
                    )}
                  </div>
                </ScrollArea>
              </CardContent>
            </Card>
          </div>

          {/* Version Differences */}
          {comparisonData.version_differences && comparisonData.version_differences.length > 0 && (
            <Card>
              <CardHeader>
                <CardTitle className="flex items-center gap-2">
                  <AlertTriangle className="h-5 w-5 text-amber-600" />
                  Version Differences
                </CardTitle>
              </CardHeader>
              <CardContent>
                <ScrollArea className="h-48">
                  <div className="space-y-2">
                    {comparisonData.version_differences.map((diff: any) => (
                      <div key={`${diff.name}-${diff.manager}`} className="flex items-center justify-between p-3 border rounded">
                        <div>
                          <p className="font-medium">{diff.name}</p>
                          <p className="text-sm text-muted-foreground">{diff.manager}</p>
                        </div>
                        <div className="flex items-center gap-2 text-sm">
                          <Badge variant="outline">{diff.version_1}</Badge>
                          <span className="text-muted-foreground">vs</span>
                          <Badge variant="outline">{diff.version_2}</Badge>
                        </div>
                      </div>
                    ))}
                  </div>
                </ScrollArea>
              </CardContent>
            </Card>
          )}
        </TabsContent>

        <TabsContent value="system" className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle>System Information Comparison</CardTitle>
            </CardHeader>
            <CardContent>
              <div className="overflow-x-auto">
                <table className="w-full text-sm">
                  <thead>
                    <tr className="border-b">
                      <th className="text-left p-2">Property</th>
                      {selectedMachines.map((machine) => (
                        <th key={machine.id} className="text-left p-2">{machine.hostname}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    <tr className="border-b">
                      <td className="p-2 font-medium">Operating System</td>
                      {selectedMachines.map((machine) => (
                        <td key={machine.id} className="p-2">{machine.os} {machine.os_version}</td>
                      ))}
                    </tr>
                    <tr className="border-b">
                      <td className="p-2 font-medium">Kernel Version</td>
                      {selectedMachines.map((machine) => (
                        <td key={machine.id} className="p-2">{machine.kernel_version || 'Unknown'}</td>
                      ))}
                    </tr>
                    <tr className="border-b">
                      <td className="p-2 font-medium">Architecture</td>
                      {selectedMachines.map((machine) => (
                        <td key={machine.id} className="p-2">{machine.arch}</td>
                      ))}
                    </tr>
                    <tr className="border-b">
                      <td className="p-2 font-medium">IP Address</td>
                      {selectedMachines.map((machine) => (
                        <td key={machine.id} className="p-2">{machine.ip_address || 'Unknown'}</td>
                      ))}
                    </tr>
                    <tr className="border-b">
                      <td className="p-2 font-medium">Snapshot Count</td>
                      {selectedMachines.map((machine) => (
                        <td key={machine.id} className="p-2">{machine.snapshot_count}</td>
                      ))}
                    </tr>
                    <tr>
                      <td className="p-2 font-medium">Package Count</td>
                      {selectedMachines.map((machine) => (
                        <td key={machine.id} className="p-2">{machine.package_count || 0}</td>
                      ))}
                    </tr>
                  </tbody>
                </table>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="snapshots" className="space-y-4">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            {selectedMachines.map((machine) => (
              <Card key={machine.id}>
                <CardHeader>
                  <CardTitle className="flex items-center gap-2">
                    <HardDrive className="h-5 w-5" />
                    {machine.hostname} Snapshots
                  </CardTitle>
                </CardHeader>
                <CardContent>
                  <div className="space-y-2">
                    <div className="flex justify-between">
                      <span className="text-muted-foreground">Total Snapshots:</span>
                      <span className="font-medium">{machine.snapshot_count}</span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-muted-foreground">Sync Status:</span>
                      <Badge variant={machine.sync_status === 'idle' ? 'default' : 'destructive'}>
                        {machine.sync_status || 'Unknown'}
                      </Badge>
                    </div>
                    {machine.last_sync && (
                      <div className="flex justify-between">
                        <span className="text-muted-foreground">Last Sync:</span>
                        <span className="text-sm">{new Date(machine.last_sync).toLocaleDateString()}</span>
                      </div>
                    )}
                  </div>
                </CardContent>
              </Card>
            ))}
          </div>
        </TabsContent>
      </Tabs>
    </motion.div>
  )
}