'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { useChartData } from '@/hooks/use-api'
import { useAppStore } from '@/lib/store'
import { XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, BarChart, Bar, Legend } from 'recharts'
import { format, parseISO } from 'date-fns'

const SERIES: Record<string, string> = {
  snapshots: 'Snapshots',
  files: 'Files captured',
}

export function ActivityChart() {
  const selectedTimeRange = useAppStore((s) => s.selectedTimeRange)
  const setSelectedTimeRange = useAppStore((s) => s.setSelectedTimeRange)
  const { data: chartData, isPending } = useChartData()
  const range = ['7d', '30d', '90d'].includes(selectedTimeRange) ? selectedTimeRange : '7d'

  return (
    <Card>
      <CardHeader>
        <div className="flex items-center justify-between">
          <CardTitle>Activity Overview</CardTitle>
          <Select value={range} onValueChange={setSelectedTimeRange}>
            <SelectTrigger className="w-36">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="7d">Last 7 days</SelectItem>
              <SelectItem value="30d">Last 30 days</SelectItem>
              <SelectItem value="90d">Last 90 days</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </CardHeader>
      <CardContent>
        {isPending ? (
          <Skeleton className="h-[260px] w-full" />
        ) : (
          <ResponsiveContainer width="100%" height={260}>
            <BarChart data={chartData ?? []}>
              <CartesianGrid strokeDasharray="3 3" className="stroke-muted" />
              <XAxis dataKey="date" tickFormatter={(d: string) => format(parseISO(d), 'MMM d')} fontSize={12} />
              <YAxis yAxisId="left" fontSize={12} allowDecimals={false} />
              <YAxis yAxisId="right" orientation="right" fontSize={12} allowDecimals={false} />
              <Tooltip
                labelFormatter={(value) => format(parseISO(String(value)), 'PPP')}
                formatter={(value, name) => [value, SERIES[String(name)] ?? String(name)]}
              />
              <Legend formatter={(name) => SERIES[String(name)] ?? String(name)} />
              <Bar yAxisId="left" dataKey="snapshots" fill="#6366f1" radius={[4, 4, 0, 0]} />
              <Bar yAxisId="right" dataKey="files" fill="#10b981" radius={[4, 4, 0, 0]} />
            </BarChart>
          </ResponsiveContainer>
        )}
      </CardContent>
    </Card>
  )
}
