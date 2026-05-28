import { test, expect } from '@playwright/test';

test.describe('Expenses Management E2E', () => {
  test('should record, edit, and delete an expense successfully', async ({ page }) => {
    await page.goto('/expenses');
    await page.waitForLoadState('networkidle');

    // 1. Record Expense
    await page.getByRole('button', { name: 'Record Expense' }).first().click();

    // Wait for dialog to open
    await expect(page.locator('.v-dialog')).toBeVisible();

    // Choose Category (Vuetify v-select inside dialog)
    await page.locator('.v-dialog .v-select').click();
    // Wait for the dropdown listbox to open
    const categoryListbox = page.getByRole('listbox', { name: 'Expense Category' });
    await expect(categoryListbox).toBeVisible({ timeout: 5000 });
    await categoryListbox.locator('.v-list-item').filter({ hasText: /utility/i }).first().click();

    // Fill amount using pressSequentially for Vue reactivity
    const amountField = page.getByLabel('Expense Amount');
    await amountField.click();
    await amountField.pressSequentially('150000', { delay: 30 });

    // Fill description
    const descField = page.getByLabel('Notes / Description');
    await descField.click();
    await descField.pressSequentially('E2E test electricity bill', { delay: 30 });

    await page.getByRole('button', { name: 'Save' }).click();

    // Assert notification and list rendering
    const toast = page.locator('.v-snackbar');
    await expect(toast).toBeVisible({ timeout: 10000 });
    await expect(toast).toContainText('Expense record created successfully!');

    // Wait for table to refresh
    await page.waitForTimeout(1000);

    // Check table row content
    const row = page.locator('tbody tr').first();
    await expect(row).toContainText(/utility/i, { timeout: 8000 });
    await expect(row).toContainText('E2E test electricity bill');
    await expect(row).toContainText(/150\.000/);

    // 2. Edit Expense
    await row.locator('.mdi-pencil-outline').click();

    // Wait for dialog to open
    await expect(page.locator('.v-dialog')).toBeVisible();

    const editAmountField = page.getByLabel('Expense Amount');
    await editAmountField.click({ clickCount: 3 });
    await editAmountField.pressSequentially('185000', { delay: 30 });

    const editDescField = page.getByLabel('Notes / Description');
    await editDescField.click({ clickCount: 3 });
    await editDescField.pressSequentially('E2E test electricity bill updated', { delay: 30 });

    await page.getByRole('button', { name: 'Save' }).click();

    // Assert updated text
    await expect(toast).toBeVisible({ timeout: 10000 });
    await expect(toast).toContainText('Expense record updated successfully!');

    await page.waitForTimeout(1000);
    await expect(row).toContainText(/185\.000/, { timeout: 8000 });
    await expect(row).toContainText('E2E test electricity bill updated');

    // 3. Delete Expense
    await row.locator('.mdi-delete-outline').click();

    // Wait for delete confirmation dialog
    await expect(page.locator('.v-dialog')).toBeVisible();
    await page.getByRole('button', { name: 'Delete' }).click();

    await expect(toast).toBeVisible({ timeout: 10000 });
    await expect(toast).toContainText('Expense record permanently deleted!');
  });
});
