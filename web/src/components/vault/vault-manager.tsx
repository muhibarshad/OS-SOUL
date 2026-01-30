'use client'

import { useState, useEffect } from 'react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Checkbox } from '@/components/ui/checkbox'
import { Textarea } from '@/components/ui/textarea'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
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
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@/components/ui/collapsible'
import { udsClient } from '@/lib/api'
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { motion, AnimatePresence } from 'framer-motion'
import { formatDistanceToNow } from 'date-fns'
import { toast } from 'sonner'
import { 
  Shield, 
  Lock, 
  Unlock, 
  Key, 
  Eye, 
  EyeOff,
  Plus,
  Download,
  Upload,
  Trash2,
  RefreshCw,
  ExternalLink,
  Copy,
  ChevronDown,
  ChevronRight,
  AlertTriangle,
  Clock,
  User,
  FileKey,
  Cloud,
  Server,
  Fingerprint,
  Mail,
  Calendar,
  Activity,
  Loader2,
  HelpCircle
} from 'lucide-react'

interface VaultSecret {
  id: string
  name: string
  category: 'ssh_key' | 'gpg_key' | 'cloud_credential' | 'custom'
  created_at: string
  updated_at: string
  metadata: {
    fingerprint?: string
    key_type?: string
    email?: string
    account_id?: string
    provider?: string
    status?: 'active' | 'needs_refresh' | 'expired'
    file_path?: string
  }
}

const categoryIcons = {
  ssh_key: Key,
  gpg_key: FileKey,
  cloud_credential: Cloud,
  custom: Server
}

const categoryLabels = {
  ssh_key: 'SSH Keys',
  gpg_key: 'GPG Keys', 
  cloud_credential: 'Cloud Credentials',
  custom: 'Custom Secrets'
}

const providerLabels = {
  aws: 'AWS',
  gcp: 'Google Cloud',
  azure: 'Azure',
  docker: 'Docker Hub',
  github: 'GitHub'
}

export function VaultManager() {
  const [isUnlockDialogOpen, setIsUnlockDialogOpen] = useState(false)
  const [isAddSecretDialogOpen, setIsAddSecretDialogOpen] = useState(false)
  const [isRecoveryDialogOpen, setIsRecoveryDialogOpen] = useState(false)
  const [isAuditLogOpen, setIsAuditLogOpen] = useState(false)
  const [password, setPassword] = useState('')
  const [showPassword, setShowPassword] = useState(false)
  const [rememberSession, setRememberSession] = useState(false)
  const [expandedCategories, setExpandedCategories] = useState<Set<string>>(new Set())
  const [newSecret, setNewSecret] = useState<{
    name: string
    category: 'ssh_key' | 'gpg_key' | 'cloud_credential' | 'custom'
    content: string
    file: File | null
  }>({
    name: '',
    category: 'ssh_key',
    content: '',
    file: null
  })

  const queryClient = useQueryClient()

  const { data: vaultStatus, isLoading: statusLoading } = useQuery({
    queryKey: ['vault-status'],
    queryFn: () => udsClient.getVaultStatus(),
    refetchInterval: 30000,
  })

  const { data: vaultSecrets, isLoading: secretsLoading } = useQuery({
    queryKey: ['vault-secrets'],
    queryFn: () => udsClient.getVaultSecrets(),
    enabled: vaultStatus && !vaultStatus.is_locked,
    refetchInterval: 60000,
  })

  const { data: auditLog } = useQuery({
    queryKey: ['vault-audit-log'],
    queryFn: () => udsClient.getVaultAuditLog(),
    enabled: vaultStatus && !vaultStatus.is_locked,
  })

  const unlockMutation = useMutation({
    mutationFn: ({ password, remember }: { password: string; remember: boolean }) =>
      udsClient.unlockVault(password, remember),
    onSuccess: () => {
      toast.success('Vault unlocked successfully')
      setIsUnlockDialogOpen(false)
      setPassword('')
      queryClient.invalidateQueries({ queryKey: ['vault-status'] })
      queryClient.invalidateQueries({ queryKey: ['vault-secrets'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to unlock vault', {
        description: error.message,
      })
    },
  })

  const lockMutation = useMutation({
    mutationFn: () => udsClient.lockVault(),
    onSuccess: () => {
      toast.success('Vault locked successfully')
      queryClient.invalidateQueries({ queryKey: ['vault-status'] })
      queryClient.invalidateQueries({ queryKey: ['vault-secrets'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to lock vault', {
        description: error.message,
      })
    },
  })

  const addSecretMutation = useMutation({
    mutationFn: (secret: unknown) => udsClient.addVaultSecret(secret),
    onSuccess: () => {
      toast.success('Secret added successfully')
      setIsAddSecretDialogOpen(false)
      setNewSecret({ name: '', category: 'ssh_key', content: '', file: null })
      queryClient.invalidateQueries({ queryKey: ['vault-secrets'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to add secret', {
        description: error.message,
      })
    },
  })

  const removeSecretMutation = useMutation({
    mutationFn: (secretId: string) => udsClient.removeVaultSecret(secretId),
    onSuccess: () => {
      toast.success('Secret removed successfully')
      queryClient.invalidateQueries({ queryKey: ['vault-secrets'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to remove secret', {
        description: error.message,
      })
    },
  })

  const syncCredentialMutation = useMutation({
    mutationFn: (secretId: string) => udsClient.syncCloudCredential(secretId),
    onSuccess: () => {
      toast.success('Credential synced successfully')
      queryClient.invalidateQueries({ queryKey: ['vault-secrets'] })
    },
    onError: (error: Error) => {
      toast.error('Failed to sync credential', {
        description: error.message,
      })
    },
  })

  // Auto-lock timer
  useEffect(() => {
    if (vaultStatus && !vaultStatus.is_locked && vaultStatus.auto_lock_after_minutes && vaultStatus.auto_lock_after_minutes > 0) {
      const timer = setTimeout(() => {
        lockMutation.mutate()
      }, vaultStatus.auto_lock_after_minutes * 60 * 1000)

      return () => clearTimeout(timer)
    }
  }, [vaultStatus, lockMutation])

  const handleUnlock = () => {
    if (password.trim()) {
      unlockMutation.mutate({ password, remember: rememberSession })
    }
  }

  const handleExportKey = async () => {
    try {
      const blob = await udsClient.exportVaultKey()
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = url
      a.download = 'vault-key.age'
      document.body.appendChild(a)
      a.click()
      document.body.removeChild(a)
      URL.revokeObjectURL(url)
      toast.success('Vault key exported successfully')
    } catch (error: unknown) {
      toast.error('Failed to export vault key', {
        description: error instanceof Error ? error.message : 'Unknown error',
      })
    }
  }

  const handleImportKey = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0]
    if (!file) return

    event.target.value = ''

    try {
      udsClient.importVaultKey(file).then(() => {
        toast.success('Vault key imported successfully')
        queryClient.invalidateQueries({ queryKey: ['vault-status'] })
      }).catch((error: unknown) => {
        toast.error('Failed to import vault key', {
          description: error instanceof Error ? error.message : 'Unknown error',
        })
      })
    } catch (error: unknown) {
      toast.error('Failed to import vault key', {
        description: error instanceof Error ? error.message : 'Unknown error',
      })
    }
  }

  const toggleCategory = (category: string) => {
    const newExpanded = new Set(expandedCategories)
    if (newExpanded.has(category)) {
      newExpanded.delete(category)
    } else {
      newExpanded.add(category)
    }
    setExpandedCategories(newExpanded)
  }

  const groupedSecrets = vaultSecrets?.reduce((acc: Record<string, VaultSecret[]>, secret: VaultSecret) => {
    if (!acc[secret.category]) {
      acc[secret.category] = []
    }
    acc[secret.category].push(secret)
    return acc
  }, {}) || {}

  const getStatusColor = (status?: string) => {
    switch (status) {
      case 'active': return 'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-300'
      case 'needs_refresh': return 'bg-yellow-100 text-yellow-800 dark:bg-yellow-900 dark:text-yellow-300'
      case 'expired': return 'bg-red-100 text-red-800 dark:bg-red-900 dark:text-red-300'
      default: return 'bg-gray-100 text-gray-800 dark:bg-gray-900 dark:text-gray-300'
    }
  }

  if (statusLoading) {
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
      {/* Vault Status Section */}
      <Card>
        <CardContent className="pt-6">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-6">
              <div className="flex items-center gap-4">
                <div className={`p-4 rounded-full ${vaultStatus?.is_locked ? 'bg-red-100 dark:bg-red-900' : 'bg-green-100 dark:bg-green-900'}`}>
                  {vaultStatus?.is_locked ? (
                    <Lock className="h-8 w-8 text-red-600 dark:text-red-400" />
                  ) : (
                    <Unlock className="h-8 w-8 text-green-600 dark:text-green-400" />
                  )}
                </div>
                <div>
                  <h2 className="text-2xl font-bold">
                    Vault is {vaultStatus?.is_locked ? 'Locked' : 'Unlocked'}
                  </h2>
                  <p className="text-muted-foreground">
                    {vaultStatus?.last_backup ? (
                      <>Last backup: {formatDistanceToNow(new Date(vaultStatus.last_backup), { addSuffix: true })}</>
                    ) : (
                      'No backup found'
                    )}
                  </p>
                  {!vaultStatus?.is_locked && vaultStatus?.auto_lock_after_minutes && vaultStatus.auto_lock_after_minutes > 0 && (
                    <p className="text-sm text-muted-foreground flex items-center gap-1 mt-1">
                      <Clock className="h-3 w-3" />
                      Auto-lock in {vaultStatus.auto_lock_after_minutes} minutes
                    </p>
                  )}
                </div>
              </div>
            </div>

            <div className="flex items-center gap-2">
              {vaultStatus?.is_locked ? (
                <Button onClick={() => setIsUnlockDialogOpen(true)}>
                  <Unlock className="h-4 w-4 mr-2" />
                  Unlock Vault
                </Button>
              ) : (
                <>
                  <Button variant="outline" onClick={() => setIsAuditLogOpen(true)}>
                    <Activity className="h-4 w-4 mr-2" />
                    Audit Log
                  </Button>
                  <Button variant="outline" onClick={() => lockMutation.mutate()}>
                    <Lock className="h-4 w-4 mr-2" />
                    Lock Vault
                  </Button>
                </>
              )}
            </div>
          </div>
        </CardContent>
      </Card>

      {/* Secrets List (when unlocked) */}
      {!vaultStatus?.is_locked && (
        <AnimatePresence>
          <motion.div
            initial={{ opacity: 0, height: 0 }}
            animate={{ opacity: 1, height: 'auto' }}
            exit={{ opacity: 0, height: 0 }}
            transition={{ duration: 0.3 }}
            className="space-y-6"
          >
            {/* Action Buttons */}
            <div className="flex items-center justify-between">
              <h3 className="text-xl font-semibold">Secrets</h3>
              <div className="flex gap-2">
                <Button variant="outline" onClick={handleExportKey}>
                  <Download className="h-4 w-4 mr-2" />
                  Backup Key
                </Button>
                <div className="relative">
                  <input
                    type="file"
                    accept=".age,.key"
                    onChange={handleImportKey}
                    className="absolute inset-0 w-full h-full opacity-0 cursor-pointer"
                  />
                  <Button variant="outline">
                    <Upload className="h-4 w-4 mr-2" />
                    Restore Key
                  </Button>
                </div>
                <Button onClick={() => setIsAddSecretDialogOpen(true)}>
                  <Plus className="h-4 w-4 mr-2" />
                  Add Secret
                </Button>
              </div>
            </div>

            {/* Secret Categories */}
            {secretsLoading ? (
              <div className="flex items-center justify-center py-12">
                <Loader2 className="h-6 w-6 animate-spin" />
              </div>
            ) : Object.keys(groupedSecrets).length > 0 ? (
              <div className="space-y-4">
                {Object.entries(groupedSecrets).map(([category, secrets]) => {
                  const Icon = categoryIcons[category as keyof typeof categoryIcons]
                  const isExpanded = expandedCategories.has(category)
                  const secretList = secrets as VaultSecret[]
                  
                  return (
                    <Card key={category}>
                      <Collapsible>
                        <CollapsibleTrigger asChild>
                          <CardHeader 
                            className="cursor-pointer hover:bg-muted/50 transition-colors"
                            onClick={() => toggleCategory(category)}
                          >
                            <div className="flex items-center justify-between">
                              <div className="flex items-center gap-3">
                                <Icon className="h-5 w-5" />
                                <CardTitle className="text-lg">
                                  {categoryLabels[category as keyof typeof categoryLabels]}
                                </CardTitle>
                                <Badge variant="secondary">{secretList.length}</Badge>
                              </div>
                              {isExpanded ? (
                                <ChevronDown className="h-4 w-4" />
                              ) : (
                                <ChevronRight className="h-4 w-4" />
                              )}
                            </div>
                          </CardHeader>
                        </CollapsibleTrigger>
                        <CollapsibleContent>
                          <CardContent className="pt-0">
                            <div className="space-y-3">
                              {secretList.map((secret) => (
                                <div key={secret.id} className="flex items-center justify-between p-3 border rounded-lg">
                                  <div className="flex-1">
                                    <div className="flex items-center gap-2 mb-1">
                                      <h4 className="font-medium">{secret.name}</h4>
                                      {secret.metadata.status && (
                                        <Badge className={getStatusColor(secret.metadata.status)}>
                                          {secret.metadata.status}
                                        </Badge>
                                      )}
                                    </div>
                                    <div className="text-sm text-muted-foreground space-y-1">
                                      {secret.metadata.fingerprint && (
                                        <div className="flex items-center gap-1">
                                          <Fingerprint className="h-3 w-3" />
                                          <span className="font-mono text-xs">{secret.metadata.fingerprint}</span>
                                        </div>
                                      )}
                                      {secret.metadata.key_type && (
                                        <div className="flex items-center gap-1">
                                          <Key className="h-3 w-3" />
                                          <span>{secret.metadata.key_type}</span>
                                        </div>
                                      )}
                                      {secret.metadata.email && (
                                        <div className="flex items-center gap-1">
                                          <Mail className="h-3 w-3" />
                                          <span>{secret.metadata.email}</span>
                                        </div>
                                      )}
                                      {secret.metadata.provider && (
                                        <div className="flex items-center gap-1">
                                          <Cloud className="h-3 w-3" />
                                          <span>{providerLabels[secret.metadata.provider as keyof typeof providerLabels] || secret.metadata.provider}</span>
                                          {secret.metadata.account_id && (
                                            <span className="text-xs">({secret.metadata.account_id})</span>
                                          )}
                                        </div>
                                      )}
                                      {secret.metadata.file_path && (
                                        <div className="flex items-center gap-1">
                                          <Server className="h-3 w-3" />
                                          <span className="font-mono text-xs">{secret.metadata.file_path}</span>
                                        </div>
                                      )}
                                      <div className="flex items-center gap-1">
                                        <Calendar className="h-3 w-3" />
                                        <span>Added {formatDistanceToNow(new Date(secret.created_at), { addSuffix: true })}</span>
                                      </div>
                                    </div>
                                  </div>
                                  
                                  <div className="flex items-center gap-1">
                                    {category === 'ssh_key' && (
                                      <Button variant="ghost" size="sm">
                                        <Eye className="h-4 w-4" />
                                      </Button>
                                    )}
                                    {category === 'gpg_key' && (
                                      <Button variant="ghost" size="sm">
                                        <ExternalLink className="h-4 w-4" />
                                      </Button>
                                    )}
                                    {category === 'cloud_credential' && secret.metadata.status === 'needs_refresh' && (
                                      <Button 
                                        variant="ghost" 
                                        size="sm"
                                        onClick={() => syncCredentialMutation.mutate(secret.id)}
                                        disabled={syncCredentialMutation.isPending}
                                      >
                                        <RefreshCw className="h-4 w-4" />
                                      </Button>
                                    )}
                                    <Button variant="ghost" size="sm">
                                      <Copy className="h-4 w-4" />
                                    </Button>
                                    <AlertDialog>
                                      <AlertDialogTrigger asChild>
                                        <Button variant="ghost" size="sm">
                                          <Trash2 className="h-4 w-4" />
                                        </Button>
                                      </AlertDialogTrigger>
                                      <AlertDialogContent>
                                        <AlertDialogHeader>
                                          <AlertDialogTitle>Remove Secret</AlertDialogTitle>
                                          <AlertDialogDescription>
                                            Are you sure you want to remove &quot;{secret.name}&quot;? This action cannot be undone.
                                          </AlertDialogDescription>
                                        </AlertDialogHeader>
                                        <AlertDialogFooter>
                                          <AlertDialogCancel>Cancel</AlertDialogCancel>
                                          <AlertDialogAction
                                            onClick={() => removeSecretMutation.mutate(secret.id)}
                                            className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                                          >
                                            Remove
                                          </AlertDialogAction>
                                        </AlertDialogFooter>
                                      </AlertDialogContent>
                                    </AlertDialog>
                                  </div>
                                </div>
                              ))}
                            </div>
                          </CardContent>
                        </CollapsibleContent>
                      </Collapsible>
                    </Card>
                  )
                })}
              </div>
            ) : (
              <Card>
                <CardContent className="pt-6">
                  <div className="text-center text-muted-foreground">
                    <Shield className="h-12 w-12 mx-auto mb-4 opacity-50" />
                    <p>No secrets stored yet</p>
                    <p className="text-sm">Add your first secret to get started</p>
                  </div>
                </CardContent>
              </Card>
            )}
          </motion.div>
        </AnimatePresence>
      )}

      {/* Unlock Dialog */}
      <Dialog open={isUnlockDialogOpen} onOpenChange={setIsUnlockDialogOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <Unlock className="h-5 w-5" />
              Unlock Vault
            </DialogTitle>
            <DialogDescription>
              Enter your vault password to access your secrets
            </DialogDescription>
          </DialogHeader>
          
          <div className="space-y-4">
            <div className="space-y-2">
              <Label htmlFor="password">Password</Label>
              <div className="relative">
                <Input
                  id="password"
                  type={showPassword ? 'text' : 'password'}
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="Enter vault password"
                  onKeyDown={(e) => e.key === 'Enter' && handleUnlock()}
                  className="pr-10"
                />
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  className="absolute right-0 top-0 h-full px-3"
                  onClick={() => setShowPassword(!showPassword)}
                >
                  {showPassword ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
                </Button>
              </div>
            </div>

            <div className="flex items-center space-x-2">
              <Checkbox
                id="remember"
                checked={rememberSession}
                onCheckedChange={(checked) => setRememberSession(checked as boolean)}
              />
              <Label htmlFor="remember" className="text-sm">
                Remember for this session
              </Label>
            </div>

            <div className="flex justify-between">
              <Button
                variant="ghost"
                onClick={() => setIsRecoveryDialogOpen(true)}
              >
                <HelpCircle className="h-4 w-4 mr-2" />
                Forgot Password?
              </Button>
              
              <div className="flex gap-2">
                <Button variant="outline" onClick={() => setIsUnlockDialogOpen(false)}>
                  Cancel
                </Button>
                <Button 
                  onClick={handleUnlock}
                  disabled={!password.trim() || unlockMutation.isPending}
                >
                  {unlockMutation.isPending ? (
                    <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                  ) : (
                    <Unlock className="h-4 w-4 mr-2" />
                  )}
                  Unlock
                </Button>
              </div>
            </div>
          </div>
        </DialogContent>
      </Dialog>

      {/* Recovery Dialog */}
      <Dialog open={isRecoveryDialogOpen} onOpenChange={setIsRecoveryDialogOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <Key className="h-5 w-5" />
              Vault Recovery
            </DialogTitle>
            <DialogDescription>
              Use your backup key to recover access to your vault
            </DialogDescription>
          </DialogHeader>
          
          <div className="space-y-4">
            <div className="p-4 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-lg">
              <div className="flex items-start gap-2">
                <AlertTriangle className="h-5 w-5 text-amber-600 dark:text-amber-400 mt-0.5" />
                <div className="text-sm">
                  <p className="font-medium text-amber-800 dark:text-amber-200">Recovery Instructions</p>
                  <ol className="mt-2 space-y-1 text-amber-700 dark:text-amber-300 list-decimal list-inside">
                    <li>Locate your vault backup key file (.age or .key)</li>
                    <li>Click &quot;Restore Key&quot; and select the file</li>
                    <li>Your vault will be unlocked automatically</li>
                  </ol>
                </div>
              </div>
            </div>

            <div className="flex justify-end gap-2">
              <Button variant="outline" onClick={() => setIsRecoveryDialogOpen(false)}>
                Cancel
              </Button>
              <div className="relative">
                <input
                  type="file"
                  accept=".age,.key"
                  onChange={handleImportKey}
                  className="absolute inset-0 w-full h-full opacity-0 cursor-pointer"
                />
                <Button>
                  <Upload className="h-4 w-4 mr-2" />
                  Restore Key
                </Button>
              </div>
            </div>
          </div>
        </DialogContent>
      </Dialog>

      {/* Add Secret Dialog */}
      <Dialog open={isAddSecretDialogOpen} onOpenChange={setIsAddSecretDialogOpen}>
        <DialogContent className="max-w-2xl">
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <Plus className="h-5 w-5" />
              Add Secret
            </DialogTitle>
            <DialogDescription>
              Add a new secret to your vault
            </DialogDescription>
          </DialogHeader>
          
          <div className="space-y-4">
            <div className="space-y-2">
              <Label>Secret Type</Label>
              <Select
                value={newSecret.category}
                onValueChange={(value) => setNewSecret(prev => ({ ...prev, category: value as VaultSecret['category'] }))}
              >
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="ssh_key">SSH Key</SelectItem>
                  <SelectItem value="gpg_key">GPG Key</SelectItem>
                  <SelectItem value="cloud_credential">Cloud Credential</SelectItem>
                  <SelectItem value="custom">Custom Secret</SelectItem>
                </SelectContent>
              </Select>
            </div>

            <div className="space-y-2">
              <Label htmlFor="secret-name">Name</Label>
              <Input
                id="secret-name"
                value={newSecret.name}
                onChange={(e) => setNewSecret(prev => ({ ...prev, name: e.target.value }))}
                placeholder="Enter secret name"
              />
            </div>

            <div className="space-y-2">
              <Label>Content</Label>
              <div className="space-y-2">
                <Textarea
                  value={newSecret.content}
                  onChange={(e) => setNewSecret(prev => ({ ...prev, content: e.target.value }))}
                  placeholder="Paste secret content here..."
                  rows={6}
                  className="font-mono text-sm"
                />
                <div className="text-center text-muted-foreground">or</div>
                <div className="relative">
                  <input
                    type="file"
                    onChange={(e) => setNewSecret(prev => ({ ...prev, file: e.target.files?.[0] || null }))}
                    className="absolute inset-0 w-full h-full opacity-0 cursor-pointer"
                  />
                  <Button variant="outline" className="w-full">
                    <Upload className="h-4 w-4 mr-2" />
                    Upload File
                  </Button>
                </div>
                {newSecret.file && (
                  <p className="text-sm text-muted-foreground">
                    Selected: {newSecret.file.name}
                  </p>
                )}
              </div>
            </div>

            <div className="flex justify-end gap-2">
              <Button variant="outline" onClick={() => setIsAddSecretDialogOpen(false)}>
                Cancel
              </Button>
              <Button 
                onClick={() => addSecretMutation.mutate(newSecret)}
                disabled={!newSecret.name.trim() || (!newSecret.content.trim() && !newSecret.file) || addSecretMutation.isPending}
              >
                {addSecretMutation.isPending ? (
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                ) : (
                  <Plus className="h-4 w-4 mr-2" />
                )}
                Add Secret
              </Button>
            </div>
          </div>
        </DialogContent>
      </Dialog>

      {/* Audit Log Dialog */}
      <Dialog open={isAuditLogOpen} onOpenChange={setIsAuditLogOpen}>
        <DialogContent className="max-w-4xl">
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <Activity className="h-5 w-5" />
              Vault Audit Log
            </DialogTitle>
            <DialogDescription>
              Recent vault access and modification history
            </DialogDescription>
          </DialogHeader>
          
          <ScrollArea className="h-96">
            <div className="space-y-2">
              {auditLog?.map((entry) => (
                <div key={entry.id} className="flex items-center justify-between p-3 border rounded-lg">
                  <div className="flex items-center gap-3">
                    <div className={`p-2 rounded-full ${
                      entry.action === 'unlock' ? 'bg-green-100 dark:bg-green-900' :
                      entry.action === 'lock' ? 'bg-red-100 dark:bg-red-900' :
                      'bg-blue-100 dark:bg-blue-900'
                    }`}>
                      {entry.action === 'unlock' ? <Unlock className="h-4 w-4" /> :
                       entry.action === 'lock' ? <Lock className="h-4 w-4" /> :
                       <Eye className="h-4 w-4" />}
                    </div>
                    <div>
                      <p className="font-medium">
                        {entry.action === 'unlock' ? 'Vault Unlocked' :
                         entry.action === 'lock' ? 'Vault Locked' :
                         entry.action === 'view' ? `Viewed ${entry.secret_name}` :
                         entry.action === 'add' ? `Added ${entry.secret_name}` :
                         entry.action === 'remove' ? `Removed ${entry.secret_name}` :
                         entry.action}
                      </p>
                      <div className="flex items-center gap-4 text-sm text-muted-foreground">
                        <span className="flex items-center gap-1">
                          <User className="h-3 w-3" />
                          {entry.user}
                        </span>
                        {entry.ip_address && (
                          <span className="flex items-center gap-1">
                            <Server className="h-3 w-3" />
                            {entry.ip_address}
                          </span>
                        )}
                        <span className="flex items-center gap-1">
                          <Clock className="h-3 w-3" />
                          {formatDistanceToNow(new Date(entry.timestamp), { addSuffix: true })}
                        </span>
                      </div>
                    </div>
                  </div>
                </div>
              ))}
              {(!auditLog || auditLog.length === 0) && (
                <div className="text-center text-muted-foreground py-8">
                  <Activity className="h-12 w-12 mx-auto mb-4 opacity-50" />
                  <p>No audit log entries found</p>
                </div>
              )}
            </div>
          </ScrollArea>
        </DialogContent>
      </Dialog>
    </motion.div>
  )
}