import { test, expect } from '@playwright/test'

test.describe('Snapshots E2E Tests', () => {
  test.beforeEach(async ({ page }) => {
    // Navigate to snapshots page
    await page.goto('http://localhost:3001/snapshots')
    
    // Wait for page to load
    await page.waitForLoadState('networkidle')
  })

  test('displays snapshots page correctly', async ({ page }) => {
    // Check page title
    await expect(page).toHaveTitle(/UDS - Snapshots/)
    
    // Check main heading
    await expect(page.getByRole('heading', { name: 'Snapshots' })).toBeVisible()
    
    // Check connection status
    await expect(page.getByText('Connected')).toBeVisible()
    
    // Check for create snapshot button
    await expect(page.getByRole('button', { name: /Create Snapshot/i })).toBeVisible()
  })

  test('creates new snapshot successfully', async ({ page }) => {
    // Click create snapshot button
    await page.getByRole('button', { name: /Create Snapshot/i }).click()
    
    // Wait for dialog to open
    await expect(page.getByRole('dialog')).toBeVisible()
    
    // Fill in snapshot description
    await page.getByLabel('Description').fill('Test E2E Snapshot')
    
    // Select options
    await page.getByLabel('Include packages').check()
    await page.getByLabel('Include configurations').check()
    await page.getByLabel('Include files').check()
    
    // Click create button
    await page.getByRole('button', { name: 'Create Snapshot' }).click()
    
    // Wait for success notification
    await expect(page.getByText('Snapshot created successfully')).toBeVisible()
    
    // Check that new snapshot appears in list
    await expect(page.getByText('Test E2E Snapshot')).toBeVisible()
  })

  test('displays snapshot progress during creation', async ({ page }) => {
    // Click create snapshot button
    await page.getByRole('button', { name: /Create Snapshot/i }).click()
    
    // Fill in details
    await page.getByLabel('Description').fill('Progress Test Snapshot')
    
    // Start creation
    await page.getByRole('button', { name: 'Create Snapshot' }).click()
    
    // Check for progress indicator
    await expect(page.getByText('Creating snapshot...')).toBeVisible()
    
    // Wait for progress bar
    await expect(page.locator('[role="progressbar"]')).toBeVisible()
    
    // Wait for completion
    await expect(page.getByText('Snapshot created successfully')).toBeVisible({ timeout: 30000 })
  })

  test('filters snapshots correctly', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Get initial count
    const initialCount = await page.locator('[data-testid="snapshot-card"]').count()
    
    // Apply date filter
    await page.getByLabel('From date').fill('2024-01-01')
    await page.getByLabel('To date').fill('2024-01-31')
    
    // Click filter button
    await page.getByRole('button', { name: 'Apply Filters' }).click()
    
    // Wait for filtered results
    await page.waitForLoadState('networkidle')
    
    // Check that filter was applied (count may be less or equal)
    const filteredCount = await page.locator('[data-testid="snapshot-card"]').count()
    expect(filteredCount).toBeLessThanOrEqual(initialCount)
  })

  test('searches snapshots by description', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Enter search term
    await page.getByLabel('Search snapshots').fill('test')
    
    // Wait for search results
    await page.waitForLoadState('networkidle')
    
    // Check that search results are displayed
    const searchResults = await page.locator('[data-testid="snapshot-card"]').count()
    expect(searchResults).toBeGreaterThan(0)
  })

  test('views snapshot details', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Click on first snapshot
    await page.locator('[data-testid="snapshot-card"]').first().click()
    
    // Check that detail panel opens
    await expect(page.getByRole('dialog')).toBeVisible()
    
    // Check for snapshot information
    await expect(page.getByText('Snapshot Details')).toBeVisible()
    await expect(page.getByText('Created:')).toBeVisible()
    await expect(page.getByText('Size:')).toBeVisible()
  })

  test('restores snapshot successfully', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Click on first snapshot
    await page.locator('[data-testid="snapshot-card"]').first().click()
    
    // Wait for detail panel
    await expect(page.getByRole('dialog')).toBeVisible()
    
    // Click restore button
    await page.getByRole('button', { name: 'Restore' }).click()
    
    // Confirm restoration
    await page.getByRole('button', { name: 'Confirm Restore' }).click()
    
    // Wait for success notification
    await expect(page.getByText('Snapshot restored successfully')).toBeVisible({ timeout: 60000 })
  })

  test('deletes snapshot successfully', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Get initial count
    const initialCount = await page.locator('[data-testid="snapshot-card"]').count()
    
    // Click on first snapshot
    await page.locator('[data-testid="snapshot-card"]').first().click()
    
    // Wait for detail panel
    await expect(page.getByRole('dialog')).toBeVisible()
    
    // Click delete button
    await page.getByRole('button', { name: 'Delete' }).click()
    
    // Confirm deletion
    await page.getByRole('button', { name: 'Confirm Delete' }).click()
    
    // Wait for success notification
    await expect(page.getByText('Snapshot deleted successfully')).toBeVisible()
    
    // Check that snapshot count decreased
    await page.waitForLoadState('networkidle')
    const finalCount = await page.locator('[data-testid="snapshot-card"]').count()
    expect(finalCount).toBeLessThan(initialCount)
  })

  test('compares snapshots', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Enable comparison mode
    await page.getByRole('button', { name: 'Compare Mode' }).click()
    
    // Select first snapshot
    await page.locator('[data-testid="snapshot-card"]').first().getByRole('checkbox').check()
    
    // Select second snapshot
    await page.locator('[data-testid="snapshot-card"]').nth(1).getByRole('checkbox').check()
    
    // Click compare button
    await page.getByRole('button', { name: 'Compare Selected' }).click()
    
    // Check that comparison view opens
    await expect(page.getByText('Snapshot Comparison')).toBeVisible()
    
    // Check for differences
    await expect(page.getByText('Differences')).toBeVisible()
  })

  test('exports snapshot', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Click on first snapshot
    await page.locator('[data-testid="snapshot-card"]').first().click()
    
    // Wait for detail panel
    await expect(page.getByRole('dialog')).toBeVisible()
    
    // Click export button
    await page.getByRole('button', { name: 'Export' }).click()
    
    // Select export format
    await page.getByLabel('Format').selectOption('json')
    
    // Start export
    await page.getByRole('button', { name: 'Export' }).click()
    
    // Wait for export completion
    await expect(page.getByText('Export completed successfully')).toBeVisible()
  })

  test('handles WebSocket real-time updates', async ({ page }) => {
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Get initial count
    const initialCount = await page.locator('[data-testid="snapshot-card"]').count()
    
    // Simulate WebSocket message (this would normally come from the backend)
    await page.evaluate(() => {
      // Mock WebSocket message
      const event = new CustomEvent('uds:message', {
        detail: {
          type: 'snapshot_created',
          data: {
            id: 'test-snapshot-123',
            description: 'Real-time test snapshot',
            size: 1024000,
            created_at: new Date().toISOString()
          }
        }
      })
      window.dispatchEvent(event)
    })
    
    // Wait for update
    await page.waitForTimeout(1000)
    
    // Check that new snapshot appears
    await expect(page.getByText('Real-time test snapshot')).toBeVisible()
    
    // Check for new snapshot banner
    await expect(page.getByText('New Snapshot Available')).toBeVisible()
  })

  test('displays loading state', async ({ page }) => {
    // Navigate to snapshots page
    await page.goto('http://localhost:3001/snapshots')
    
    // Check for loading indicators
    await expect(page.getByText('Loading snapshots...')).toBeVisible()
    
    // Wait for loading to complete
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Check that loading indicator is gone
    await expect(page.getByText('Loading snapshots...')).not.toBeVisible()
  })

  test('handles error states gracefully', async ({ page }) => {
    // Mock network error
    await page.route('**/api/v1/snapshots', route => {
      route.fulfill({
        status: 500,
        contentType: 'application/json',
        body: JSON.stringify({ error: 'Internal server error' })
      })
    })
    
    // Navigate to snapshots page
    await page.goto('http://localhost:3001/snapshots')
    
    // Check for error message
    await expect(page.getByText('Failed to load snapshots')).toBeVisible()
    
    // Check for retry button
    await expect(page.getByRole('button', { name: 'Retry' })).toBeVisible()
  })

  test('validates snapshot creation form', async ({ page }) => {
    // Click create snapshot button
    await page.getByRole('button', { name: /Create Snapshot/i }).click()
    
    // Try to create without description
    await page.getByRole('button', { name: 'Create Snapshot' }).click()
    
    // Check for validation error
    await expect(page.getByText('Description is required')).toBeVisible()
    
    // Fill description
    await page.getByLabel('Description').fill('Valid Description')
    
    // Try to create again
    await page.getByRole('button', { name: 'Create Snapshot' }).click()
    
    // Should proceed without validation error
    await expect(page.getByText('Description is required')).not.toBeVisible()
  })

  test('handles large snapshot lists efficiently', async ({ page }) => {
    // Mock large number of snapshots
    await page.addInitScript(() => {
      // Mock API response with many snapshots
      const snapshots = Array.from({ length: 100 }, (_, i) => ({
        id: `snapshot-${i}`,
        description: `Test snapshot ${i}`,
        created_at: new Date().toISOString(),
        size: 1024000 + i * 1000
      }))
      
      // Intercept API call
      window.fetch = new Proxy(window.fetch, {
        apply(target, thisArg, args: Parameters<typeof fetch>) {
          if (String(args[0]).includes('/api/v1/snapshots')) {
            return Promise.resolve(new Response(JSON.stringify(snapshots)))
          }
          return target.apply(thisArg, args)
        }
      })
    })
    
    // Navigate to snapshots page
    await page.goto('http://localhost:3001/snapshots')
    
    // Wait for snapshots to load
    await page.waitForSelector('[data-testid="snapshot-card"]')
    
    // Check pagination
    await expect(page.getByRole('button', { name: 'Next' })).toBeVisible()
    
    // Check that page loads quickly
    const loadTime = await page.evaluate(() => performance.now())
    expect(loadTime).toBeLessThan(3000) // Should load within 3 seconds
  })

  test('maintains state during navigation', async ({ page }) => {
    // Apply filters
    await page.getByLabel('Search snapshots').fill('test')
    
    // Navigate to another page
    await page.goto('http://localhost:3001/')
    
    // Navigate back to snapshots
    await page.goto('http://localhost:3001/snapshots')
    
    // Check that filters are maintained
    await expect(page.getByLabel('Search snapshots')).toHaveValue('test')
  })

  test('supports keyboard navigation', async ({ page }) => {
    // Focus on first snapshot
    await page.keyboard.press('Tab')
    await page.keyboard.press('Tab')
    
    // Press Enter to open details
    await page.keyboard.press('Enter')
    
    // Check that detail panel opened
    await expect(page.getByRole('dialog')).toBeVisible()
    
    // Press Escape to close
    await page.keyboard.press('Escape')
    
    // Check that detail panel closed
    await expect(page.getByRole('dialog')).not.toBeVisible()
  })

  test('displays responsive design', async ({ page }) => {
    // Test mobile view
    await page.setViewportSize({ width: 375, height: 667 })
    
    // Check mobile layout
    await expect(page.getByRole('button', { name: 'Menu' })).toBeVisible()
    
    // Test tablet view
    await page.setViewportSize({ width: 768, height: 1024 })
    
    // Check tablet layout
    await expect(page.getByRole('button', { name: 'Create Snapshot' })).toBeVisible()
    
    // Test desktop view
    await page.setViewportSize({ width: 1920, height: 1080 })
    
    // Check desktop layout
    await expect(page.getByRole('heading', { name: 'Snapshots' })).toBeVisible()
  })
})
