# Snapshots Management System

A comprehensive snapshot management interface for the UDS web dashboard with advanced filtering, comparison, and restoration capabilities.

## 🚀 Features Overview

### 📊 **Complete Snapshots Management**
- **Timeline View**: Vertical timeline with detailed snapshot cards
- **Advanced Filtering**: Filter by machine, date range, and tags
- **Comparison Mode**: Side-by-side snapshot comparison
- **Detail Panel**: Comprehensive snapshot information
- **Real-time Updates**: Live status updates via WebSocket

### 🎯 **Layout Structure**
```
┌─────────────────────────────────────────────────────────────┐
│ Header: Title + "New Snapshot" Button                      │
├─────────────────────────────────────────────────────────────┤
│ Filter Bar: Machine | Date Range | Tags | Compare Mode     │
├─────────────────────────────────────────────────────────────┤
│ Timeline (2/3 width)           │ Detail Panel (1/3 width)  │
│ ┌─────────────────────────────┐ │ ┌─────────────────────────┐ │
│ │ Snapshot Card 1             │ │ │ Selected Snapshot       │ │
│ │ - ID, Timestamp, Machine    │ │ │ - Full Metadata         │ │
│ │ - Packages, Files, Size     │ │ │ - Package Breakdown     │ │
│ │ - Git Commit, Tags          │ │ │ - Top Changed Files     │ │
│ │ - Actions: View/Restore     │ │ │ - Diff Summary          │ │
│ └─────────────────────────────┘ │ │ - Restore Button        │ │
│ ┌─────────────────────────────┐ │ └─────────────────────────┘ │
│ │ Snapshot Card 2             │ │                           │
│ └─────────────────────────────┘ │                           │
└─────────────────────────────────────────────────────────────┘
```

## 🎨 **Timeline Features**

### **Snapshot Cards Display**
- **Snapshot ID**: Short hash (first 8 characters)
- **Timestamp**: Relative time + absolute timestamp
- **Machine Name**: Source machine hostname
- **Metrics**: Package count, file count, total size
- **Git Commit**: Truncated commit hash (if available)
- **Tags**: Colored badges for categorization
- **Status Indicators**: Completion and sync status

### **Interactive Elements**
- **Click to Select**: View detailed information
- **Action Buttons**: View, Restore, Compare, Delete
- **Dropdown Menu**: Additional actions
- **Timeline Connectors**: Visual flow between snapshots

### **Visual Design**
- **Timeline Dots**: Color-coded selection indicators
- **Hover Effects**: Smooth transitions and shadows
- **Loading States**: Skeleton placeholders
- **Animations**: Staggered card loading with Framer Motion

## 🔍 **Advanced Filtering**

### **Machine Filter**
```typescript
// Filter by specific machine
<Select value={filters.machine || 'all'} onValueChange={handleMachineChange}>
  <SelectItem value="all">All Machines</SelectItem>
  {machines?.map(machine => (
    <SelectItem key={machine.id} value={machine.id}>
      {machine.hostname}
    </SelectItem>
  ))}
</Select>
```

### **Date Range Filter**
- **From Date**: Start date picker
- **To Date**: End date picker
- **Visual Indicator**: Badge showing active date filters

### **Tags Filter**
- **Add Tags**: Input field with Enter key support
- **Remove Tags**: Click X on tag badges
- **Multiple Selection**: Support for multiple tag filters
- **Visual Count**: Badge showing number of active tags

### **Filter State Management**
```typescript
const [filters, setFilters] = useState<{
  machine?: string
  tags?: string[]
  dateFrom?: string
  dateTo?: string
}>({})
```

## 📋 **Snapshot Detail Panel**

### **Comprehensive Metadata**
- **Basic Info**: ID, message, timestamp, machine
- **Metrics**: Package count, file count, storage size
- **Git Integration**: Commit hash display
- **Status Tracking**: Completion and sync status
- **Tags Display**: All associated tags

### **Package Breakdown Chart**
```typescript
// Recharts pie chart showing package distribution
<PieChart>
  <Pie
    data={chartData}
    labelLine={false}
    label={({ name, value }) => `${name}: ${value}`}
    outerRadius={80}
    dataKey="value"
  >
    {chartData.map((entry, index) => (
      <Cell key={`cell-${index}`} fill={entry.color} />
    ))}
  </Pie>
  <Tooltip />
  <Legend />
</PieChart>
```

### **Top Changed Files**
- **File List**: Most recently modified files
- **File Icons**: Type-specific icons
- **Code Display**: Monospace font for file paths

### **Diff Summary**
- **Added Packages**: Green indicator with count
- **Removed Packages**: Red indicator with count  
- **Modified Files**: Yellow indicator with count
- **Visual Cards**: Color-coded summary cards

### **Restore Functionality**
- **Confirmation Dialog**: Safety confirmation
- **Progress Tracking**: Real-time restore progress
- **Error Handling**: Graceful failure management

## ⚖️ **Comparison Mode**

### **Selection Interface**
- **Toggle Mode**: Compare mode activation button
- **Selection Limit**: Maximum 2 snapshots
- **Visual Feedback**: Selected snapshots highlighted
- **Clear Selection**: Reset comparison state

### **Side-by-Side Comparison**
```typescript
interface SnapshotComparison {
  snapshot_a: Snapshot
  snapshot_b: Snapshot
  added_packages: Package[]
  removed_packages: Package[]
  modified_packages: Array<{
    name: string
    old_version: string
    new_version: string
    manager: string
  }>
  // ... file differences
}
```

### **Visual Diff Display**
- **Added Items**: Green background with + icon
- **Removed Items**: Red background with - icon
- **Modified Items**: Yellow background with ~ icon
- **Version Changes**: Old version → New version arrows

### **Comparison Categories**
1. **Package Changes**: Added, removed, updated packages
2. **File Changes**: Modified, added, removed files
3. **Summary Stats**: Numerical overview of changes
4. **Timeline Context**: Snapshot timestamps and metadata

## 🛠 **Create Snapshot Dialog**

### **Enhanced Form**
- **Message Field**: Optional description textarea
- **Tags Field**: Comma-separated tags input
- **Progress Indicator**: Real-time creation progress
- **Status Messages**: Step-by-step progress updates

### **Progress Stages**
```typescript
// Simulated progress with realistic stages
setProgress(10)  // "Scanning files..."
setProgress(30)  // "Capturing packages..."
setProgress(60)  // "Processing data..."
setProgress(90)  // "Finalizing snapshot..."
setProgress(100) // Complete
```

### **Form Validation**
- **Optional Fields**: All fields are optional
- **Tag Processing**: Automatic trimming and deduplication
- **Error Handling**: User-friendly error messages

## 🔄 **Real-time Updates**

### **WebSocket Integration**
- **Live Status**: Real-time snapshot status updates
- **Progress Updates**: Live creation/restore progress
- **Automatic Refresh**: Query invalidation on events

### **Toast Notifications**
- **Success Messages**: Confirmation of operations
- **Error Messages**: Detailed error information
- **Progress Updates**: Operation status changes

## 🎭 **Animations & UX**

### **Framer Motion Animations**
```typescript
// Staggered timeline loading
<motion.div
  initial={{ opacity: 0, y: 20 }}
  animate={{ opacity: 1, y: 0 }}
  transition={{ duration: 0.3, delay: index * 0.05 }}
>

// Panel transitions
<AnimatePresence mode="wait">
  {selectedSnapshot && (
    <motion.div
      initial={{ opacity: 0, x: 20 }}
      animate={{ opacity: 1, x: 0 }}
      exit={{ opacity: 0, x: 20 }}
    >
```

### **Interactive Elements**
- **Hover Effects**: Scale and shadow transitions
- **Loading States**: Skeleton placeholders
- **Selection Feedback**: Visual selection indicators
- **Smooth Transitions**: Panel switching animations

## 📱 **Responsive Design**

### **Layout Adaptation**
- **Desktop**: 3-column layout (timeline + detail panel)
- **Tablet**: 2-column layout with collapsible panel
- **Mobile**: Single column with modal detail view

### **Touch Interactions**
- **Swipe Gestures**: Navigate between snapshots
- **Touch Targets**: Appropriately sized buttons
- **Scroll Optimization**: Smooth scrolling performance

## 🔧 **Technical Implementation**

### **State Management**
```typescript
// Local component state for UI interactions
const [selectedSnapshot, setSelectedSnapshot] = useState<Snapshot | null>(null)
const [compareMode, setCompareMode] = useState(false)
const [selectedForComparison, setSelectedForComparison] = useState<string[]>([])

// React Query for server state
const { data: snapshots, isLoading } = useSnapshots(filters)
const { data: comparison } = useSnapshotComparison(snapshotA, snapshotB)
```

### **API Integration**
- **Filtered Queries**: Dynamic API calls based on filters
- **Optimistic Updates**: Immediate UI feedback
- **Error Boundaries**: Graceful error handling
- **Cache Management**: Efficient data caching

### **Performance Optimizations**
- **Virtual Scrolling**: Handle large snapshot lists
- **Memoization**: Prevent unnecessary re-renders
- **Lazy Loading**: Load details on demand
- **Debounced Filters**: Optimize filter API calls

The snapshots management system provides a comprehensive, user-friendly interface for managing development environment snapshots with advanced features like comparison, filtering, and real-time updates.