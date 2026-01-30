'use client'

import { useState, useEffect } from 'react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { Textarea } from '@/components/ui/textarea'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Badge } from '@/components/ui/badge'
import { Separator } from '@/components/ui/separator'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from '@/components/ui/dialog'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import { udsClient } from '@/lib/api'
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { motion } from 'framer-motion'
import { toast } from 'sonner'
import { 
  Settings, 
  GitBranch, 
  FolderOpen, 
  Shield, 
  Wrench,
  Sun,
  Moon,
  Monitor,
  TestTube,
  Download,
  Upload,
  Trash2,
  RotateCcw,
  Plus,
  X,
  Eye,
  EyeOff,
  Lock,
  Unlock,
  AlertTriangle,
  CheckCircle,
  Loader2
} from 'lucide-react'

interface SettingsFormData {
  general: {
    machine_name: string
    default_snapshot_message: string
    auto_snapshot_frequency: string
    enable_notifications: boolean
    theme: string
  }
  sync: {
    git_remote_url: string
    auto_sync_enabled: boolean
    sync_on_package_install: boolean
    sync_on_config_change: boolean
    conflict_resolution: string
    git_credentials: {
      type: string
      ssh_key_path?: string
      https_token?: string
    }
  }
  tracking: {
    tracked_directories: string[]
    udsignore_patterns: string
    max_file_size_mb: number
    binary_file_handling: string
  }
  vault: {
    status: string
    encryption_method: string
    tracked_secret_locations: string[]
    auto_lock_after_minutes: number
  }
  advanced: {
    database_path: string
    log_level: string
  }
}

export function SettingsForm() {
  const [activeTab, setActiveTab] = useState('general')
  const [formData, setFormData] = useState<SettingsFormData | null>(null)
  const [hasChanges, setHasChanges] = useState(false)
  const [showToken, setShowToken] = useState(false)
  const [newDirectory, setNewDirectory] = useState('')
  const [newSecretLocation, setNewSecretLocation] = useState('')
  const [testingConnection, setTestingConnection] = useState(false)
  
  const queryClient = useQueryClient()

  const { data: settings, isLoading } = useQuery({
    queryKey: ['settings'],
    queryFn: () => udsClient.getSettings(),
  })

  const saveSettingsMutation = useMutation({
    mutationFn: (data: SettingsFormData) => udsClient.updateSettings(data),
    onSuccess: () => {
      toast.success('Settings saved successfully')
      setHasChanges(false)
      queryClient.invalidateQueries({ queryKey: ['settings'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to save settings', {
        description: error.message,
      })
    },
  })

  const testConnectionMutation = useMutation({
    mutationFn: ({ url, credentials }: { url: string; credentials: unknown }) =>
      udsClient.testGitConnection(url, credentials),
    onSuccess: (result) => {
      if (result.success) {
        toast.success('Git connection successful')
      } else {
        toast.error('Git connection failed', {
          description: result.message,
        })
      }
    },
    onError: (error: Error) => {
      toast.error('Failed to test connection', {
        description: error.message,
      })
    },
  })

  const clearCacheMutation = useMutation({
    mutationFn: () => udsClient.clearCache(),
    onSuccess: () => {
      toast.success('Cache cleared successfully')
    },
    onError: (error: Error) => {
      toast.error('Failed to clear cache', {
        description: error.message,
      })
    },
  })

  const resetSettingsMutation = useMutation({
    mutationFn: () => udsClient.resetToDefaults(),
    onSuccess: () => {
      toast.success('Settings reset to defaults')
      queryClient.invalidateQueries({ queryKey: ['settings'] })
      setHasChanges(false)
    },
    onError: (error: Error) => {
      toast.error('Failed to reset settings', {
        description: error.message,
      })
    },
  })

  useEffect(() => {
    if (settings && !formData) {
      setFormData(settings)
    }
  }, [settings, formData])

  const updateFormData = (section: keyof SettingsFormData, field: string, value: unknown) => {
    if (!formData) return
    
    setFormData(prev => ({
      ...prev!,
      [section]: {
        ...prev![section],
        [field]: value
      }
    }))
    setHasChanges(true)
  }

  const handleSave = () => {
    if (formData) {
      saveSettingsMutation.mutate(formData)
    }
  }

  const handleDiscard = () => {
    if (settings) {
      setFormData(settings)
      setHasChanges(false)
    }
  }

  const handleTestConnection = () => {
    if (!formData) return
    
    setTestingConnection(true)
    testConnectionMutation.mutate({
      url: formData.sync.git_remote_url,
      credentials: formData.sync.git_credentials
    })
    setTimeout(() => setTestingConnection(false), 2000)
  }

  const addDirectory = () => {
    if (!formData || !newDirectory.trim()) return
    
    const updatedDirectories = [...formData.tracking.tracked_directories, newDirectory.trim()]
    updateFormData('tracking', 'tracked_directories', updatedDirectories)
    setNewDirectory('')
  }

  const removeDirectory = (index: number) => {
    if (!formData) return
    
    const updatedDirectories = formData.tracking.tracked_directories.filter((_, i) => i !== index)
    updateFormData('tracking', 'tracked_directories', updatedDirectories)
  }

  const addSecretLocation = () => {
    if (!formData || !newSecretLocation.trim()) return
    
    const updatedLocations = [...formData.vault.tracked_secret_locations, newSecretLocation.trim()]
    updateFormData('vault', 'tracked_secret_locations', updatedLocations)
    setNewSecretLocation('')
  }

  const removeSecretLocation = (index: number) => {
    if (!formData) return
    
    const updatedLocations = formData.vault.tracked_secret_locations.filter((_, i) => i !== index)
    updateFormData('vault', 'tracked_secret_locations', updatedLocations)
  }

  const handleExportSettings = async () => {
    try {
      const blob = await udsClient.exportSettings()
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      a.download = 'uds-settings.json'
      document.body.appendChild(a)
      a.click()
      document.body.removeChild(a)
      URL.revokeObjectURL(url)
      toast.success('Settings exported successfully')
    } catch (error: unknown) {
      toast.error('Failed to export settings', {
        description: error instanceof Error ? error.message : 'Unknown error',
      })
    }
  }

  const handleImportSettings = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0]
    if (!file) return

    // Reset the input
    event.target.value = ''

    try {
      udsClient.importSettings(file).then(() => {
        toast.success('Settings imported successfully')
        queryClient.invalidateQueries({ queryKey: ['settings'] })
      }).catch((error: unknown) => {
        toast.error('Failed to import settings', {
          description: error instanceof Error ? error.message : 'Unknown error',
        })
      })
    } catch (error: unknown) {
      toast.error('Failed to import settings', {
        description: error instanceof Error ? error.message : 'Unknown error',
      })
    }
  }

  if (isLoading || !formData) {
    return (
      <div className="flex items-center justify-center py-12">
        <Loader2 className="h-8 w-8 animate-spin" />
      </div>
    )
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5 }}
      className="space-y-6"
    >
      <Tabs value={activeTab} onValueChange={setActiveTab} className="space-y-6">
        <TabsList className="grid w-full grid-cols-5">
          <TabsTrigger value="general" className="flex items-center gap-2">
            <Settings className="h-4 w-4" />
            General
          </TabsTrigger>
          <TabsTrigger value="sync" className="flex items-center gap-2">
            <GitBranch className="h-4 w-4" />
            Sync
          </TabsTrigger>
          <TabsTrigger value="tracking" className="flex items-center gap-2">
            <FolderOpen className="h-4 w-4" />
            Tracking
          </TabsTrigger>
          <TabsTrigger value="vault" className="flex items-center gap-2">
            <Shield className="h-4 w-4" />
            Vault
          </TabsTrigger>
          <TabsTrigger value="advanced" className="flex items-center gap-2">
            <Wrench className="h-4 w-4" />
            Advanced
          </TabsTrigger>
        </TabsList>

        {/* General Tab */}
        <TabsContent value="general" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>General Settings</CardTitle>
            </CardHeader>
            <CardContent className="space-y-6">
              <div className="space-y-2">
                <Label htmlFor="machine-name">Machine Name</Label>
                <Input
                  id="machine-name"
                  value={formData.general.machine_name}
                  onChange={(e) => updateFormData('general', 'machine_name', e.target.value)}
                  placeholder="Enter machine name"
                />
              </div>

              <div className="space-y-2">
                <Label htmlFor="snapshot-message">Default Snapshot Message Template</Label>
                <Input
                  id="snapshot-message"
                  value={formData.general.default_snapshot_message}
                  onChange={(e) => updateFormData('general', 'default_snapshot_message', e.target.value)}
                  placeholder="e.g., Automated snapshot on ${date}"
                />
                <p className="text-sm text-muted-foreground">
                  Use $&#123;date&#125;, $&#123;time&#125;, $&#123;hostname&#125; as placeholders
                </p>
              </div>

              <div className="space-y-2">
                <Label>Auto-snapshot Frequency</Label>
                <Select
                  value={formData.general.auto_snapshot_frequency}
                  onValueChange={(value) => updateFormData('general', 'auto_snapshot_frequency', value)}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="off">Disabled</SelectItem>
                    <SelectItem value="30min">Every 30 minutes</SelectItem>
                    <SelectItem value="1hr">Every hour</SelectItem>
                    <SelectItem value="6hr">Every 6 hours</SelectItem>
                    <SelectItem value="12hr">Every 12 hours</SelectItem>
                    <SelectItem value="24hr">Daily</SelectItem>
                  </SelectContent>
                </Select>
              </div>

              <div className="flex items-center justify-between">
                <div>
                  <Label>Enable Notifications</Label>
                  <p className="text-sm text-muted-foreground">
                    Show desktop notifications for snapshots and sync events
                  </p>
                </div>
                <Switch
                  checked={formData.general.enable_notifications}
                  onCheckedChange={(checked) => updateFormData('general', 'enable_notifications', checked)}
                />
              </div>

              <div className="space-y-2">
                <Label>Theme</Label>
                <Select
                  value={formData.general.theme}
                  onValueChange={(value) => updateFormData('general', 'theme', value)}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="light">
                      <div className="flex items-center gap-2">
                        <Sun className="h-4 w-4" />
                        Light
                      </div>
                    </SelectItem>
                    <SelectItem value="dark">
                      <div className="flex items-center gap-2">
                        <Moon className="h-4 w-4" />
                        Dark
                      </div>
                    </SelectItem>
                    <SelectItem value="auto">
                      <div className="flex items-center gap-2">
                        <Monitor className="h-4 w-4" />
                        System
                      </div>
                    </SelectItem>
                  </SelectContent>
                </Select>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        {/* Sync Tab */}
        <TabsContent value="sync" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Git Sync Configuration</CardTitle>
            </CardHeader>
            <CardContent className="space-y-6">
              <div className="space-y-2">
                <Label htmlFor="git-url">Git Remote URL</Label>
                <div className="flex gap-2">
                  <Input
                    id="git-url"
                    value={formData.sync.git_remote_url}
                    onChange={(e) => updateFormData('sync', 'git_remote_url', e.target.value)}
                    placeholder="https://github.com/user/repo.git"
                    className="flex-1"
                  />
                  <Button
                    variant="outline"
                    onClick={handleTestConnection}
                    disabled={testingConnection || !formData.sync.git_remote_url}
                  >
                    {testingConnection ? (
                      <Loader2 className="h-4 w-4 animate-spin" />
                    ) : (
                      <TestTube className="h-4 w-4" />
                    )}
                    Test
                  </Button>
                </div>
              </div>

              <div className="flex items-center justify-between">
                <div>
                  <Label>Auto Sync Enabled</Label>
                  <p className="text-sm text-muted-foreground">
                    Automatically sync changes to remote repository
                  </p>
                </div>
                <Switch
                  checked={formData.sync.auto_sync_enabled}
                  onCheckedChange={(checked) => updateFormData('sync', 'auto_sync_enabled', checked)}
                />
              </div>

              <div className="flex items-center justify-between">
                <div>
                  <Label>Sync on Package Install</Label>
                  <p className="text-sm text-muted-foreground">
                    Automatically sync when packages are installed
                  </p>
                </div>
                <Switch
                  checked={formData.sync.sync_on_package_install}
                  onCheckedChange={(checked) => updateFormData('sync', 'sync_on_package_install', checked)}
                />
              </div>

              <div className="flex items-center justify-between">
                <div>
                  <Label>Sync on Config Change</Label>
                  <p className="text-sm text-muted-foreground">
                    Automatically sync when configuration files change
                  </p>
                </div>
                <Switch
                  checked={formData.sync.sync_on_config_change}
                  onCheckedChange={(checked) => updateFormData('sync', 'sync_on_config_change', checked)}
                />
              </div>

              <div className="space-y-2">
                <Label>Conflict Resolution Strategy</Label>
                <Select
                  value={formData.sync.conflict_resolution}
                  onValueChange={(value) => updateFormData('sync', 'conflict_resolution', value)}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="remote_wins">Remote wins (overwrite local)</SelectItem>
                    <SelectItem value="local_wins">Local wins (overwrite remote)</SelectItem>
                    <SelectItem value="manual">Manual resolution required</SelectItem>
                  </SelectContent>
                </Select>
              </div>

              <Separator />

              <div className="space-y-4">
                <Label>Git Credentials</Label>
                <Select
                  value={formData.sync.git_credentials.type}
                  onValueChange={(value) => updateFormData('sync', 'git_credentials', { ...formData.sync.git_credentials, type: value })}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="ssh">SSH Key</SelectItem>
                    <SelectItem value="https">HTTPS Token</SelectItem>
                  </SelectContent>
                </Select>

                {formData.sync.git_credentials.type === 'ssh' ? (
                  <div className="space-y-2">
                    <Label htmlFor="ssh-key">SSH Key Path</Label>
                    <Input
                      id="ssh-key"
                      value={formData.sync.git_credentials.ssh_key_path || ''}
                      onChange={(e) => updateFormData('sync', 'git_credentials', { 
                        ...formData.sync.git_credentials, 
                        ssh_key_path: e.target.value 
                      })}
                      placeholder="/home/user/.ssh/id_rsa"
                    />
                  </div>
                ) : (
                  <div className="space-y-2">
                    <Label htmlFor="https-token">HTTPS Token</Label>
                    <div className="relative">
                      <Input
                        id="https-token"
                        type={showToken ? 'text' : 'password'}
                        value={formData.sync.git_credentials.https_token || ''}
                        onChange={(e) => updateFormData('sync', 'git_credentials', { 
                          ...formData.sync.git_credentials, 
                          https_token: e.target.value 
                        })}
                        placeholder="ghp_xxxxxxxxxxxxxxxxxxxx"
                        className="pr-10"
                      />
                      <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        className="absolute right-0 top-0 h-full px-3"
                        onClick={() => setShowToken(!showToken)}
                      >
                        {showToken ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
                      </Button>
                    </div>
                  </div>
                )}
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        {/* Tracking Tab */}
        <TabsContent value="tracking" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>File Tracking Configuration</CardTitle>
            </CardHeader>
            <CardContent className="space-y-6">
              <div className="space-y-4">
                <div className="flex items-center justify-between">
                  <Label>Tracked Directories</Label>
                  <Dialog>
                    <DialogTrigger asChild>
                      <Button variant="outline" size="sm">
                        <Plus className="h-4 w-4 mr-2" />
                        Add Directory
                      </Button>
                    </DialogTrigger>
                    <DialogContent>
                      <DialogHeader>
                        <DialogTitle>Add Tracked Directory</DialogTitle>
                        <DialogDescription>
                          Enter the full path to the directory you want to track
                        </DialogDescription>
                      </DialogHeader>
                      <div className="space-y-4">
                        <Input
                          value={newDirectory}
                          onChange={(e) => setNewDirectory(e.target.value)}
                          placeholder="/home/user/.config/app"
                        />
                        <div className="flex justify-end gap-2">
                          <DialogTrigger asChild>
                            <Button variant="outline">Cancel</Button>
                          </DialogTrigger>
                          <DialogTrigger asChild>
                            <Button onClick={addDirectory} disabled={!newDirectory.trim()}>
                              Add Directory
                            </Button>
                          </DialogTrigger>
                        </div>
                      </div>
                    </DialogContent>
                  </Dialog>
                </div>

                <ScrollArea className="h-32 w-full border rounded-md p-4">
                  <div className="space-y-2">
                    {formData.tracking.tracked_directories.map((dir, index) => (
                      <div key={index} className="flex items-center justify-between bg-muted p-2 rounded">
                        <span className="text-sm font-mono">{dir}</span>
                        <Button
                          variant="ghost"
                          size="sm"
                          onClick={() => removeDirectory(index)}
                        >
                          <X className="h-4 w-4" />
                        </Button>
                      </div>
                    ))}
                    {formData.tracking.tracked_directories.length === 0 && (
                      <p className="text-sm text-muted-foreground text-center py-4">
                        No directories tracked yet
                      </p>
                    )}
                  </div>
                </ScrollArea>
              </div>

              <div className="space-y-2">
                <Label htmlFor="udsignore">Ignore Patterns (.udsignore)</Label>
                <Textarea
                  id="udsignore"
                  value={formData.tracking.udsignore_patterns}
                  onChange={(e) => updateFormData('tracking', 'udsignore_patterns', e.target.value)}
                  placeholder="*.log&#10;*.tmp&#10;.cache/&#10;node_modules/"
                  rows={6}
                  className="font-mono text-sm"
                />
                <p className="text-sm text-muted-foreground">
                  One pattern per line. Supports glob patterns and directory exclusions.
                </p>
              </div>

              <div className="space-y-2">
                <Label htmlFor="max-file-size">Maximum File Size (MB)</Label>
                <Input
                  id="max-file-size"
                  type="number"
                  min="1"
                  max="1000"
                  value={formData.tracking.max_file_size_mb}
                  onChange={(e) => updateFormData('tracking', 'max_file_size_mb', parseInt(e.target.value) || 10)}
                />
                <p className="text-sm text-muted-foreground">
                  Files larger than this will be ignored during tracking
                </p>
              </div>

              <div className="space-y-2">
                <Label>Binary File Handling</Label>
                <Select
                  value={formData.tracking.binary_file_handling}
                  onValueChange={(value) => updateFormData('tracking', 'binary_file_handling', value)}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="include">Include all binary files</SelectItem>
                    <SelectItem value="exclude">Exclude all binary files</SelectItem>
                    <SelectItem value="ask">Ask for each binary file</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        {/* Vault Tab */}
        <TabsContent value="vault" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Vault Configuration</CardTitle>
            </CardHeader>
            <CardContent className="space-y-6">
              <div className="flex items-center justify-between">
                <div>
                  <Label>Vault Status</Label>
                  <p className="text-sm text-muted-foreground">
                    Current vault encryption status
                  </p>
                </div>
                <Badge variant={formData.vault.status === 'unlocked' ? 'default' : 'secondary'}>
                  {formData.vault.status === 'unlocked' ? (
                    <Unlock className="h-3 w-3 mr-1" />
                  ) : (
                    <Lock className="h-3 w-3 mr-1" />
                  )}
                  {formData.vault.status}
                </Badge>
              </div>

              <div className="space-y-2">
                <Label>Encryption Method</Label>
                <Input
                  value={formData.vault.encryption_method}
                  disabled
                  className="bg-muted"
                />
                <p className="text-sm text-muted-foreground">
                  Encryption method cannot be changed after vault creation
                </p>
              </div>

              <div className="space-y-2">
                <Label>Auto-lock After</Label>
                <Select
                  value={formData.vault.auto_lock_after_minutes.toString()}
                  onValueChange={(value) => updateFormData('vault', 'auto_lock_after_minutes', parseInt(value))}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="5">5 minutes</SelectItem>
                    <SelectItem value="15">15 minutes</SelectItem>
                    <SelectItem value="30">30 minutes</SelectItem>
                    <SelectItem value="60">1 hour</SelectItem>
                    <SelectItem value="240">4 hours</SelectItem>
                    <SelectItem value="0">Never</SelectItem>
                  </SelectContent>
                </Select>
              </div>

              <Separator />

              <div className="space-y-4">
                <div className="flex items-center justify-between">
                  <Label>Tracked Secret Locations</Label>
                  <Dialog>
                    <DialogTrigger asChild>
                      <Button variant="outline" size="sm">
                        <Plus className="h-4 w-4 mr-2" />
                        Add Location
                      </Button>
                    </DialogTrigger>
                    <DialogContent>
                      <DialogHeader>
                        <DialogTitle>Add Secret Location</DialogTitle>
                        <DialogDescription>
                          Enter the path to a directory containing secrets to track
                        </DialogDescription>
                      </DialogHeader>
                      <div className="space-y-4">
                        <Input
                          value={newSecretLocation}
                          onChange={(e) => setNewSecretLocation(e.target.value)}
                          placeholder="/home/user/.ssh"
                        />
                        <div className="flex justify-end gap-2">
                          <DialogTrigger asChild>
                            <Button variant="outline">Cancel</Button>
                          </DialogTrigger>
                          <DialogTrigger asChild>
                            <Button onClick={addSecretLocation} disabled={!newSecretLocation.trim()}>
                              Add Location
                            </Button>
                          </DialogTrigger>
                        </div>
                      </div>
                    </DialogContent>
                  </Dialog>
                </div>

                <ScrollArea className="h-32 w-full border rounded-md p-4">
                  <div className="space-y-2">
                    {formData.vault.tracked_secret_locations.map((location, index) => (
                      <div key={index} className="flex items-center justify-between bg-muted p-2 rounded">
                        <span className="text-sm font-mono">{location}</span>
                        <Button
                          variant="ghost"
                          size="sm"
                          onClick={() => removeSecretLocation(index)}
                        >
                          <X className="h-4 w-4" />
                        </Button>
                      </div>
                    ))}
                    {formData.vault.tracked_secret_locations.length === 0 && (
                      <p className="text-sm text-muted-foreground text-center py-4">
                        No secret locations tracked yet
                      </p>
                    )}
                  </div>
                </ScrollArea>
              </div>

              <div className="flex gap-2">
                <Button variant="outline" className="flex-1">
                  <Download className="h-4 w-4 mr-2" />
                  Backup Vault Key
                </Button>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        {/* Advanced Tab */}
        <TabsContent value="advanced" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Advanced Settings</CardTitle>
            </CardHeader>
            <CardContent className="space-y-6">
              <div className="space-y-2">
                <Label htmlFor="database-path">Database Path</Label>
                <div className="flex gap-2">
                  <Input
                    id="database-path"
                    value={formData.advanced.database_path}
                    disabled
                    className="flex-1 bg-muted"
                  />
                  <Button variant="outline" disabled>
                    Browse
                  </Button>
                </div>
                <p className="text-sm text-muted-foreground">
                  Database location cannot be changed while UDS is running
                </p>
              </div>

              <div className="space-y-2">
                <Label>Log Level</Label>
                <Select
                  value={formData.advanced.log_level}
                  onValueChange={(value) => updateFormData('advanced', 'log_level', value)}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="error">Error</SelectItem>
                    <SelectItem value="warn">Warning</SelectItem>
                    <SelectItem value="info">Info</SelectItem>
                    <SelectItem value="debug">Debug</SelectItem>
                  </SelectContent>
                </Select>
              </div>

              <Separator />

              <div className="space-y-4">
                <Label>Maintenance</Label>
                <div className="flex gap-2">
                  <Button
                    variant="outline"
                    onClick={() => clearCacheMutation.mutate()}
                    disabled={clearCacheMutation.isPending}
                  >
                    {clearCacheMutation.isPending ? (
                      <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                    ) : (
                      <Trash2 className="h-4 w-4 mr-2" />
                    )}
                    Clear Cache
                  </Button>

                  <AlertDialog>
                    <AlertDialogTrigger asChild>
                      <Button variant="outline">
                        <RotateCcw className="h-4 w-4 mr-2" />
                        Reset to Defaults
                      </Button>
                    </AlertDialogTrigger>
                    <AlertDialogContent>
                      <AlertDialogHeader>
                        <AlertDialogTitle>Reset Settings to Defaults?</AlertDialogTitle>
                        <AlertDialogDescription>
                          This will reset all settings to their default values. This action cannot be undone.
                        </AlertDialogDescription>
                      </AlertDialogHeader>
                      <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                          onClick={() => resetSettingsMutation.mutate()}
                          className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                        >
                          Reset Settings
                        </AlertDialogAction>
                      </AlertDialogFooter>
                    </AlertDialogContent>
                  </AlertDialog>
                </div>
              </div>

              <Separator />

              <div className="space-y-4">
                <Label>Import/Export</Label>
                <div className="flex gap-2">
                  <Button variant="outline" onClick={handleExportSettings}>
                    <Download className="h-4 w-4 mr-2" />
                    Export Settings
                  </Button>

                  <div className="relative">
                    <input
                      type="file"
                      accept=".json"
                      onChange={handleImportSettings}
                      className="absolute inset-0 w-full h-full opacity-0 cursor-pointer"
                    />
                    <Button variant="outline">
                      <Upload className="h-4 w-4 mr-2" />
                      Import Settings
                    </Button>
                  </div>
                </div>
              </div>
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>

      {/* Action Buttons */}
      <div className="flex items-center justify-between pt-6 border-t">
        <div className="flex items-center gap-2">
          {hasChanges && (
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <AlertTriangle className="h-4 w-4 text-amber-500" />
              You have unsaved changes
            </div>
          )}
        </div>
        
        <div className="flex gap-2">
          <Button
            variant="outline"
            onClick={handleDiscard}
            disabled={!hasChanges || saveSettingsMutation.isPending}
          >
            Discard Changes
          </Button>
          <Button
            onClick={handleSave}
            disabled={!hasChanges || saveSettingsMutation.isPending}
          >
            {saveSettingsMutation.isPending ? (
              <Loader2 className="h-4 w-4 mr-2 animate-spin" />
            ) : (
              <CheckCircle className="h-4 w-4 mr-2" />
            )}
            Save Settings
          </Button>
        </div>
      </div>
    </motion.div>
  )
}