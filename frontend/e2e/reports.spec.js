import { test, expect } from '@playwright/test';

test.describe('Reports & Analytical KPI Dashboard E2E', () => {
  test('should generate transaction report and validate UI components', async ({ page }) => {
    await page.goto('/reports');
    await page.waitForLoadState('networkidle');

    // Select date range — last 30 days to today
    const getTodayDateString = () => new Date().toISOString().split('T')[0];
    const get30DaysAgoDateString = () => {
      const d = new Date();
      d.setDate(d.getDate() - 30);
      return d.toISOString().split('T')[0];
    };

    // Fill date inputs (type="date" uses fill() reliably)
    await page.locator('input[type="date"]').first().fill(get30DaysAgoDateString());
    await page.locator('input[type="date"]').nth(1).fill(getTodayDateString());

    // Generate report
    await page.getByRole('button', { name: 'Generate Report' }).click();

    const toast = page.locator('.v-snackbar');
    await expect(toast).toBeVisible({ timeout: 10000 });
    await expect(toast).toContainText('Report compiled successfully!');

    // Wait for report data to render
    await page.waitForTimeout(1500);

    // Check if there are transactions in the table
    const transactionRows = page.locator('tbody tr').filter({ hasNotText: 'No sales recorded' });
    const rowCount = await transactionRows.count();

    if (rowCount > 0) {
      // Data is present — test full flow with invoice details and export
      const firstRow = transactionRows.first();
      await expect(firstRow).toBeVisible({ timeout: 8000 });

      // Click View Details on first transaction
      await firstRow.getByRole('button', { name: 'View Details' }).click();

      const detailsDialog = page.locator('.v-dialog');
      await expect(detailsDialog).toBeVisible({ timeout: 8000 });
      await expect(detailsDialog).toContainText('Invoice details');
      await expect(detailsDialog).toContainText('Purchased Items');

      await page.getByRole('button', { name: 'Close' }).click();
      await expect(detailsDialog).not.toBeVisible({ timeout: 5000 });

      // Test Excel Export Download trigger
      const [download] = await Promise.all([
        page.waitForEvent('download', { timeout: 10000 }),
        page.getByRole('button', { name: 'Export Excel' }).click(),
      ]);

      const filename = download.suggestedFilename();
      expect(filename).toContain('transaction_report');
      expect(filename).toContain('.csv');
    } else {
      // No transactions — just verify UI rendered (KPI cards, empty state message)
      console.log('[Reports Test] No transactions found — verifying empty state UI...');
      const tableContent = page.locator('tbody');
      await expect(tableContent).toContainText('No sales recorded in the selected range.');
    }
  });
});
