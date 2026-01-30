'use client'

import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Textarea } from '@/components/ui/textarea'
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
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { udsClient } from '@/lib/api'
import { motion } from 'framer-motion'
import { toast } from 'sonner'
import { 
  Monitor, 
  Copy, 
  Download,
  QrCode,
  Terminal,
  Smartphone,
  Loader2,
  CheckCircle,
  AlertCircle
} from 'lucide-react'

interface AddMachineDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
}

export function AddMachineDialog({ open, onOpenChange }: AddMachineDialogProps) {
  const [activeTab, setActiveTab] = useState('setup')
  const [setupMethod, setSetupMethod] = useState<'manual' | 'script' | 'qr'>('manual')
  const [machineName, setMachineName] = useState('')
  const [machineDescription, setMachineDescription] = useState('')
  const [connectionKey, setConnectionKey] = useState('')

  const queryClient = useQueryClient()

  const generateKeyMutation = useMutation({
    mutationFn: () => udsClient.generateMachineKey(),
    onSuccess: (data: any) => {
      setConnectionKey(data.key)
      toast.success('Connection key generated')
    },
    onError: (error: Error) => {
      toast.error('Failed to generate connection key', {
        description: error.message,
      })
    },
  })

  const addMachineMutation = useMutation({
    mutationFn: (data: { name: string; description: string; key: string }) =>
      udsClient.addMachine(data),
    onSuccess: () => {
      toast.success('Machine added successfully')
      queryClient.invalidateQueries({ queryKey: ['machines'] })
      onOpenChange(false)
      resetForm()
    },
    onError: (error: Error) => {
      toast.error('Failed to add machine', {
        description: error.message,
      })
    },
  })

  const resetForm = () => {
    setMachineName('')
    setMachineDescription('')
    setConnectionKey('')
    setActiveTab('setup')
    setSetupMethod('manual')
  }

  const handleGenerateKey = () => {
    if (!machineName.trim()) {
      toast.error('Please enter a machine name first')
      return
    }
    generateKeyMutation.mutate()
  }

  const handleAddMachine = () => {
    if (!machineName.trim() || !connectionKey.trim()) {
      toast.error('Please fill in all required fields')
      return
    }
    addMachineMutation.mutate({
      name: machineName,
      description: machineDescription,
      key: connectionKey
    })
  }

  const copyToClipboard = (text: string) => {
    navigator.clipboard.writeText(text)
    toast.success('Copied to clipboard')
  }

  const installScript = `#!/bin/bash
# UDS Installation Script
curl -fsSL https://get.uds.dev/install.sh | bash
uds connect --key="${connectionKey}"
uds sync`

  const manualInstructions = [
    'Install UDS on the target machine',
    'Run: uds init',
    `Run: uds connect --key="${connectionKey}"`,
    'Run: uds sync to start syncing'
  ]

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-w-4xl max-h-[80vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Monitor className="h-5 w-5" />
            Add New Machine
          </DialogTitle>
          <DialogDescription>
            Set up UDS on another device to sync your configurations and packages
          </DialogDescription>
        </DialogHeader>

        <Tabs value={activeTab} onValueChange={setActiveTab} className="space-y-4">
          <TabsList className="grid w-full grid-cols-3">
            <TabsTrigger value="setup">Machine Setup</TabsTrigger>
            <TabsTrigger value="install" disabled={!connectionKey}>Installation</TabsTrigger>
            <TabsTrigger value="verify" disabled={!connectionKey}>Verification</TabsTrigger>
          </TabsList>

          <TabsContent value="setup" className="space-y-4">
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.3 }}
              className="space-y-4"
            >
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div className="space-y-4">
                  <div className="space-y-2">
                    <Label htmlFor="machine-name">Machine Name *</Label>
                    <Input
                      id="machine-name"
                      value={machineName}
                      onChange={(e) => setMachineName(e.target.value)}
                      placeholder="e.g., work-laptop, home-desktop"
                    />
                  </div>

                  <div className="space-y-2">
                    <Label htmlFor="machine-description">Description</Label>
                    <Textarea
                      id="machine-description"
                      value={machineDescription}
                      onChange={(e) => setMachineDescription(e.target.value)}
                      placeholder="Optional description for this machine"
                      rows={3}
                    />
                  </div>

                  <div className="space-y-2">
                    <Label>Setup Method</Label>
                    <Select value={setupMethod} onValueChange={(value: any) => setSetupMethod(value)}>
                      <SelectTrigger>
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="manual">Manual Setup</SelectItem>
                        <SelectItem value="script">Installation Script</SelectItem>
                        <SelectItem value="qr">QR Code (Mobile)</SelectItem>
                      </SelectContent>
                    </Select>
                  </div>

                  <Button 
                    onClick={handleGenerateKey}
                    disabled={!machineName.trim() || generateKeyMutation.isPending}
                    className="w-full"
                  >
                    {generateKeyMutation.isPending ? (
                      <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                    ) : (
                      <Monitor className="h-4 w-4 mr-2" />
                    )}
                    Generate Connection Key
                  </Button>
                </div>

                <div className="space-y-4">
                  <Card>
                    <CardHeader>
                      <CardTitle className="text-lg">Setup Methods</CardTitle>
                    </CardHeader>
                    <CardContent className="space-y-3">
                      <div className="flex items-start gap-3">
                        <Terminal className="h-5 w-5 mt-0.5 text-blue-600" />
                        <div>
                          <p className="font-medium">Manual Setup</p>
                          <p className="text-sm text-muted-foreground">
                            Step-by-step instructions for manual installation
                          </p>
                        </div>
                      </div>
                      
                      <div className="flex items-start gap-3">
                        <Download className="h-5 w-5 mt-0.5 text-green-600" />
                        <div>
                          <p className="font-medium">Installation Script</p>
                          <p className="text-sm text-muted-foreground">
                            Automated script for quick setup
                          </p>
                        </div>
                      </div>
                      
                      <div className="flex items-start gap-3">
                        <Smartphone className="h-5 w-5 mt-0.5 text-purple-600" />
                        <div>
                          <p className="font-medium">QR Code</p>
                          <p className="text-sm text-muted-foreground">
                            Scan with mobile device for easy setup
                          </p>
                        </div>
                      </div>
                    </CardContent>
                  </Card>

                  {connectionKey && (
                    <Card>
                      <CardHeader>
                        <CardTitle className="text-lg flex items-center gap-2">
                          <CheckCircle className="h-5 w-5 text-green-600" />
                          Connection Key Generated
                        </CardTitle>
                      </CardHeader>
                      <CardContent>
                        <div className="space-y-2">
                          <Label>Connection Key</Label>
                          <div className="flex gap-2">
                            <Input
                              value={connectionKey}
                              readOnly
                              className="font-mono text-sm"
                            />
                            <Button
                              variant="outline"
                              size="sm"
                              onClick={() => copyToClipboard(connectionKey)}
                            >
                              <Copy className="h-4 w-4" />
                            </Button>
                          </div>
                          <p className="text-xs text-muted-foreground">
                            This key expires in 24 hours
                          </p>
                        </div>
                      </CardContent>
                    </Card>
                  )}
                </div>
              </div>
            </motion.div>
          </TabsContent>

          <TabsContent value="install" className="space-y-4">
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.3 }}
              className="space-y-4"
            >
              {setupMethod === 'manual' && (
                <Card>
                  <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                      <Terminal className="h-5 w-5" />
                      Manual Installation Instructions
                    </CardTitle>
                  </CardHeader>
                  <CardContent>
                    <ol className="space-y-3 list-decimal list-inside">
                      {manualInstructions.map((instruction, index) => (
                        <li key={index} className="flex items-start gap-2">
                          <span className="text-sm">{instruction}</span>
                          {instruction.includes('uds connect') && (
                            <Button
                              variant="ghost"
                              size="sm"
                              onClick={() => copyToClipboard(instruction.split(': ')[1])}
                            >
                              <Copy className="h-3 w-3" />
                            </Button>
                          )}
                        </li>
                      ))}
                    </ol>
                  </CardContent>
                </Card>
              )}

              {setupMethod === 'script' && (
                <Card>
                  <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                      <Download className="h-5 w-5" />
                      Installation Script
                    </CardTitle>
                  </CardHeader>
                  <CardContent>
                    <div className="space-y-4">
                      <p className="text-sm text-muted-foreground">
                        Run this script on the target machine to automatically install and configure UDS:
                      </p>
                      <div className="relative">
                        <pre className="bg-muted p-4 rounded-lg text-sm overflow-x-auto">
                          <code>{installScript}</code>
                        </pre>
                        <Button
                          variant="outline"
                          size="sm"
                          className="absolute top-2 right-2"
                          onClick={() => copyToClipboard(installScript)}
                        >
                          <Copy className="h-4 w-4" />
                        </Button>
                      </div>
                      <div className="flex gap-2">
                        <Button
                          variant="outline"
                          onClick={() => copyToClipboard(installScript)}
                        >
                          <Copy className="h-4 w-4 mr-2" />
                          Copy Script
                        </Button>
                        <Button
                          variant="outline"
                          onClick={() => {
                            const blob = new Blob([installScript], { type: 'text/plain' })
                            const url = URL.createObjectURL(blob)
                            const a = document.createElement('a')
                            a.href = url
                            a.download = 'install-uds.sh'
                            document.body.appendChild(a)
                            a.click()
                            document.body.removeChild(a)
                            URL.revokeObjectURL(url)
                          }}
                        >
                          <Download className="h-4 w-4 mr-2" />
                          Download Script
                        </Button>
                      </div>
                    </div>
                  </CardContent>
                </Card>
              )}

              {setupMethod === 'qr' && (
                <Card>
                  <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                      <QrCode className="h-5 w-5" />
                      QR Code Setup
                    </CardTitle>
                  </CardHeader>
                  <CardContent>
                    <div className="text-center space-y-4">
                      <div className="w-48 h-48 mx-auto bg-muted rounded-lg flex items-center justify-center">
                        <QrCode className="h-24 w-24 text-muted-foreground" />
                      </div>
                      <p className="text-sm text-muted-foreground">
                        Scan this QR code with the UDS mobile app to automatically configure the connection
                      </p>
                      <Badge variant="secondary">QR Code contains connection key</Badge>
                    </div>
                  </CardContent>
                </Card>
              )}
            </motion.div>
          </TabsContent>

          <TabsContent value="verify" className="space-y-4">
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.3 }}
              className="space-y-4"
            >
              <Card>
                <CardHeader>
                  <CardTitle className="flex items-center gap-2">
                    <AlertCircle className="h-5 w-5" />
                    Waiting for Connection
                  </CardTitle>
                </CardHeader>
                <CardContent>
                  <div className="text-center space-y-4">
                    <Loader2 className="h-12 w-12 mx-auto animate-spin text-muted-foreground" />
                    <div>
                      <p className="font-medium">Waiting for &quot;{machineName}&quot; to connect...</p>
                      <p className="text-sm text-muted-foreground">
                        Complete the installation on the target machine to establish the connection
                      </p>
                    </div>
                    <div className="space-y-2">
                      <p className="text-sm font-medium">Connection will be established when:</p>
                      <ul className="text-sm text-muted-foreground space-y-1">
                        <li>• UDS is installed on the target machine</li>
                        <li>• The connection key is used successfully</li>
                        <li>• Initial sync is completed</li>
                      </ul>
                    </div>
                  </div>
                </CardContent>
              </Card>
            </motion.div>
          </TabsContent>
        </Tabs>

        <div className="flex justify-between pt-4 border-t">
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <div className="flex gap-2">
            {activeTab === 'setup' && connectionKey && (
              <Button onClick={() => setActiveTab('install')}>
                Next: Installation
              </Button>
            )}
            {activeTab === 'install' && (
              <Button onClick={() => setActiveTab('verify')}>
                Next: Verification
              </Button>
            )}
            {activeTab === 'verify' && (
              <Button 
                onClick={handleAddMachine}
                disabled={addMachineMutation.isPending}
              >
                {addMachineMutation.isPending ? (
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                ) : (
                  <CheckCircle className="h-4 w-4 mr-2" />
                )}
                Complete Setup
              </Button>
            )}
          </div>
        </div>
      </DialogContent>
    </Dialog>
  )
}