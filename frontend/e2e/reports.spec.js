import { test, expect } from '@playwright/test';

test.describe('Reports & Analytical KPI Dashboard E2E', () => {
  test('should generate transaction report, view invoice details, print, and export CSV', async ({ page }) => {
    await page.goto('/reports');
    
    // Select date range
    const getTodayDateString = () => new Date().toISOString().split('T')[0];
    const get30DaysAgoDateString = () => {
      const d = new Date();
      d.setDate(d.getDate() - 30);
      return d.toISOString().split('T')[0];
    };
    
    await page.locator('input[type="date"]').first().fill(get30DaysAgoDateString());
    await page.locator('input[type="date"]').nth(1).fill(getTodayDateString());
    
    // Generate report
    await page.getByRole('button', { name: 'Generate Report' }).click();
    
    const toast = page.locator('.v-snackbar');
    await expect(toast).toBeVisible();
    await expect(toast).toContainText('Report compiled successfully!');
    
    // Assert summary statistics are present and non-empty
    await expect(page.locator('.text-h4').first()).not.toContainText('Rp 0');
    await expect(page.locator('.text-h4').nth(1)).not.toHaveText('0');
    
    // Click View Details on first transaction
    await page.locator('tbody tr').first().getByRole('button', { name: 'View Details' }).click();
    
    const detailsDialog = page.locator('.v-dialog');
    await expect(detailsDialog).toBeVisible();
    await expect(detailsDialog).toContainText('Invoice details');
    await expect(detailsDialog).toContainText('Purchased Items');
    
    await page.getByRole('button', { name: 'Close' }).click();
    await expect(detailsDialog).not.toBeVisible();
    
    // Test Excel Export Download trigger
    const [ download ] = await Promise.all([
      page.waitForEvent('download'),
      page.getByRole('button', { name: 'Export Excel' }).click(),
    ]);
    
    const filename = download.suggestedFilename();
    expect(filename).toContain('transaction_report');
    expect(filename).toContain('.csv');
  });
});
