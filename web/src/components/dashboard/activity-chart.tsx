'use client'

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { useChartData } from '@/hooks/use-dashboard-data'
import { useDashboardStore } from '@/store/dashboard'
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, BarChart, Bar } from 'recharts'
import { format, parseISO } from 'date-fns'

export function ActivityChart() {
  const { selectedTimeRange, setSelectedTimeRange } = useDashboardStore()
  const { data: chartData, isLoading } = useChartData()

  const formatXAxisLabel = (dateStr: string) => {
    const date = parseISO(dateStr)
    switch (selectedTimeRange) {
      case '24h':
        return format(date, 'HH:mm')
      case '7d':
        return format(date, 'MMM dd')
      case '30d':
        return format(date, 'MMM dd')
      case '90d':
        return format(date, 'MMM dd')
      default:
        return format(date, 'MMM dd')
    }
  }

  if (isLoading) {
    return (
      <Card className="col-span-4">
        <CardHeader>
          <div className="flex items-center justify-between">
            <CardTitle>Activity Overview</CardTitle>
            <Skeleton className="h-8 w-24" />
          </div>
        </CardHeader>
        <CardContent>
          <Skeleton className="h-80 w-full" />
        </CardContent>
      </Card>
    )
  }

  return (
    <Card className="col-span-4">
      <CardHeader>
        <div className="flex items-center justify-between">
          <CardTitle>Activity Overview</CardTitle>
          <Select value={selectedTimeRange} onValueChange={setSelectedTimeRange}>
            <SelectTrigger className="w-32">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="24h">Last 24h</SelectItem>
              <SelectItem value="7d">Last 7 days</SelectItem>
              <SelectItem value="30d">Last 30 days</SelectItem>
              <SelectItem value="90d">Last 90 days</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </CardHeader>
      <CardContent>
        <ResponsiveContainer width="100%" height={300}>
          <BarChart data={chartData}>
            <CartesianGrid strokeDasharray="3 3" />
            <XAxis 
              dataKey="date" 
              tickFormatter={formatXAxisLabel}
              fontSize={12}
            />
            <YAxis fontSize={12} />
            <Tooltip 
              labelFormatter={(value) => format(parseISO(value as string), 'PPP')}
              formatter={(value, name) => [
                value,
                name === 'sessions' ? 'Sessions' : 
                name === 'items' ? 'Items' : 'Size (MB)'
              ]}
            />
            <Bar dataKey="sessions" fill="#8884d8" name="sessions" />
            <Bar dataKey="items" fill="#82ca9d" name="items" />
          </BarChart>
        </ResponsiveContainer>
      </CardContent>
    </Card>
  )
}