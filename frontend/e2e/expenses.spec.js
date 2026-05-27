import { test, expect } from '@playwright/test';

test.describe('Expenses Management E2E', () => {
  test('should record, edit, and delete an expense successfully', async ({ page }) => {
    await page.goto('/expenses');
    
    // 1. Record Expense
    await page.getByRole('button', { name: 'Record Expense' }).first().click();
    
    // Choose Category (Vuetify v-select)
    await page.locator('.v-dialog .v-select').click();
    await page.locator('.v-list-item:has-text("utility")').click();
    
    // Fill details
    await page.getByLabel('Expense Amount').fill('150000');
    await page.getByLabel('Notes / Description').fill('E2E test electricity bill');
    
    await page.getByRole('button', { name: 'Save' }).click();
    
    // Assert notification and list rendering
    const toast = page.locator('.v-snackbar');
    await expect(toast).toBeVisible();
    await expect(toast).toContainText('Expense record created successfully!');
    
    // Check table row content
    const row = page.locator('tbody tr').first();
    await expect(row).toContainText(/utility/i);
    await expect(row).toContainText('E2E test electricity bill');
    await expect(row).toContainText(/150\.000/);
    
    // 2. Edit Expense
    await row.locator('.mdi-pencil-outline').click();
    await page.getByLabel('Expense Amount').fill('185000');
    await page.getByLabel('Notes / Description').fill('E2E test electricity bill updated');
    await page.getByRole('button', { name: 'Save' }).click();
    
    // Assert updated text
    await expect(toast).toBeVisible();
    await expect(toast).toContainText('Expense record updated successfully!');
    await expect(row).toContainText(/185\.000/);
    await expect(row).toContainText('E2E test electricity bill updated');
    
    // 3. Delete Expense
    await row.locator('.mdi-delete-outline').click();
    await page.getByRole('button', { name: 'Delete' }).click();
    
    await expect(toast).toBeVisible();
    await expect(toast).toContainText('Expense record permanently deleted!');
  });
});
