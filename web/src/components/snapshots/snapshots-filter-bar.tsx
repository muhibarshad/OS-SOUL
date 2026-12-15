'use client'

import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@/components/ui/popover'
import { Badge } from '@/components/ui/badge'
import { useMachines, type SnapshotFilters } from '@/hooks/use-api'
import { useState } from 'react'
import { motion } from 'framer-motion'
import { 
  Filter, 
  X, 
  Calendar,
  Monitor,
  Tag,
  GitCompare
} from 'lucide-react'

interface SnapshotsFilterBarProps {
  filters: SnapshotFilters
  onFiltersChange: (filters: SnapshotFilters) => void
  compareMode: boolean
  onToggleCompareMode: () => void
  selectedForComparison: string[]
  onClearComparison: () => void
  onStartComparison: () => void
}

export function SnapshotsFilterBar({
  filters,
  onFiltersChange,
  compareMode,
  onToggleCompareMode,
  selectedForComparison,
  onClearComparison,
  onStartComparison,
}: SnapshotsFilterBarProps) {
  const { data: machines } = useMachines()
  const [tagInput, setTagInput] = useState('')

  const handleMachineChange = (machine: string) => {
    onFiltersChange({
      ...filters,
      machine: machine === 'all' ? undefined : machine
    })
  }

  const handleDateFromChange = (date: string) => {
    onFiltersChange({
      ...filters,
      dateFrom: date || undefined
    })
  }

  const handleDateToChange = (date: string) => {
    onFiltersChange({
      ...filters,
      dateTo: date || undefined
    })
  }

  const handleAddTag = () => {
    if (tagInput.trim() && !filters.tags?.includes(tagInput.trim())) {
      onFiltersChange({
        ...filters,
        tags: [...(filters.tags || []), tagInput.trim()]
      })
      setTagInput('')
    }
  }

  const handleRemoveTag = (tag: string) => {
    onFiltersChange({
      ...filters,
      tags: filters.tags?.filter(t => t !== tag)
    })
  }

  const handleClearFilters = () => {
    onFiltersChange({})
  }

  const hasActiveFilters = filters.machine || filters.tags?.length || filters.dateFrom || filters.dateTo

  return (
    <motion.div
      initial={{ opacity: 0, y: -10 }}
      animate={{ opacity: 1, y: 0 }}
      className="flex flex-wrap items-center gap-4 p-4 bg-muted/50 rounded-lg"
    >
      {/* Machine Filter */}
      <div className="flex items-center gap-2">
        <Monitor className="h-4 w-4 text-muted-foreground" />
        <Select value={filters.machine || 'all'} onValueChange={handleMachineChange}>
          <SelectTrigger className="w-40">
            <SelectValue placeholder="All Machines" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="all">All Machines</SelectItem>
            {machines?.map((machine) => (
              <SelectItem key={machine.id} value={machine.id}>
                {machine.hostname}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      {/* Date Range Filter */}
      <Popover>
        <PopoverTrigger asChild>
          <Button variant="outline" className="gap-2">
            <Calendar className="h-4 w-4" />
            Date Range
            {(filters.dateFrom || filters.dateTo) && (
              <Badge variant="secondary" className="ml-1">
                {filters.dateFrom && filters.dateTo ? '2' : '1'}
              </Badge>
            )}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-80">
          <div className="space-y-4">
            <div className="space-y-2">
              <Label htmlFor="date-from">From</Label>
              <Input
                id="date-from"
                type="date"
                value={filters.dateFrom || ''}
                onChange={(e) => handleDateFromChange(e.target.value)}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="date-to">To</Label>
              <Input
                id="date-to"
                type="date"
                value={filters.dateTo || ''}
                onChange={(e) => handleDateToChange(e.target.value)}
              />
            </div>
          </div>
        </PopoverContent>
      </Popover>

      {/* Tags Filter */}
      <Popover>
        <PopoverTrigger asChild>
          <Button variant="outline" className="gap-2">
            <Tag className="h-4 w-4" />
            Tags
            {!!filters.tags?.length && (
              <Badge variant="secondary" className="ml-1">
                {filters.tags.length}
              </Badge>
            )}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-80">
          <div className="space-y-4">
            <div className="flex gap-2">
              <Input
                placeholder="Add tag..."
                value={tagInput}
                onChange={(e) => setTagInput(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') handleAddTag()
                }}
              />
              <Button onClick={handleAddTag} size="sm">
                Add
              </Button>
            </div>
            {filters.tags && filters.tags.length > 0 && (
              <div className="flex flex-wrap gap-1">
                {filters.tags.map((tag) => (
                  <Badge key={tag} variant="secondary" className="gap-1">
                    {tag}
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-auto p-0 hover:bg-transparent"
                      onClick={() => handleRemoveTag(tag)}
                    >
                      <X className="h-3 w-3" />
                    </Button>
                  </Badge>
                ))}
              </div>
            )}
          </div>
        </PopoverContent>
      </Popover>

      {/* Compare Mode Toggle */}
      <Button
        variant={compareMode ? "default" : "outline"}
        onClick={onToggleCompareMode}
        className="gap-2"
      >
        <GitCompare className="h-4 w-4" />
        Compare Mode
        {selectedForComparison.length > 0 && (
          <Badge variant="secondary" className="ml-1">
            {selectedForComparison.length}
          </Badge>
        )}
      </Button>

      {compareMode && selectedForComparison.length === 2 && (
        <Button size="sm" onClick={onStartComparison} className="gap-2">
          <GitCompare className="h-3 w-3" />
          Compare selected
        </Button>
      )}

      {/* Clear Comparison */}
      {selectedForComparison.length > 0 && (
        <Button
          variant="ghost"
          size="sm"
          onClick={onClearComparison}
          className="gap-2 text-muted-foreground"
        >
          <X className="h-3 w-3" />
          Clear Selection
        </Button>
      )}

      <div className="flex-1" />

      {/* Clear Filters */}
      {hasActiveFilters && (
        <Button
          variant="ghost"
          size="sm"
          onClick={handleClearFilters}
          className="gap-2 text-muted-foreground"
        >
          <X className="h-3 w-3" />
          Clear Filters
        </Button>
      )}

      {/* Active Filters Display */}
      {hasActiveFilters && (
        <div className="flex items-center gap-2">
          <Filter className="h-4 w-4 text-muted-foreground" />
          <span className="text-sm text-muted-foreground">
            {[
              filters.machine && `Machine: ${machines?.find(m => m.id === filters.machine)?.hostname}`,
              filters.tags?.length && `Tags: ${filters.tags.length}`,
              (filters.dateFrom || filters.dateTo) && 'Date Range'
            ].filter(Boolean).join(', ')}
          </span>
        </div>
      )}
    </motion.div>
  )
}