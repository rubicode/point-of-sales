import { test, expect } from '@playwright/test';

test.describe('POS Cashier Operations & Catalog Integration E2E', () => {
  test('should create product, restock, checkout via Cashier, and verify invoice receipt', async ({ page }) => {
    // 1. Create a Product
    await page.goto('/products');
    await page.getByRole('button', { name: 'Add Product' }).click();
    
    await page.getByLabel('Product Name').fill('E2E Testing Apple');
    await page.getByLabel('SKU Code').fill('E2E-APPLE-001');
    await page.getByLabel('Purchase Price').fill('8000');
    await page.getByLabel('Selling Price').fill('15000');
    await page.getByLabel('Minimum Stock Threshold').fill('5');
    
    await page.getByRole('button', { name: 'Save' }).click();
    
    await expect(page.getByText('Product created successfully!')).toBeVisible();
    
    // 2. Adjust Stock (Restock)
    await page.goto('/inventory');
    await page.getByRole('button', { name: 'Adjust Stock' }).click();
    
    // Choose product
    await page.locator('.v-dialog .v-select').first().click();
    await page.locator('.v-list-item:has-text("E2E Testing Apple")').click();
    
    // Adjust quantity
    await page.getByPlaceholder('e.g. 10').fill('25');
    await page.getByLabel('Notes / Reason').fill('E2E seeding stock');
    
    await page.getByRole('button', { name: 'Submit' }).click();
    await expect(page.getByText('Stock adjusted successfully!')).toBeVisible();
    
    // 3. Cashier Workspace Checkout
    await page.goto('/cashier');
    
    // Search product in barcode/SKU input box
    const barcodeInput = page.getByPlaceholder('Scan barcode or type SKU...');
    await barcodeInput.fill('E2E-APPLE-001');
    await barcodeInput.press('Enter');
    
    // Assert cart contains the product
    const cartItem = page.locator('.cart-item-row').first();
    await expect(cartItem).toContainText('E2E Testing Apple');
    await expect(cartItem).toContainText(/15\.000/);
    
    // Apply Discount
    await page.getByLabel(/Discount/).fill('3000');
    
    // Validate Grand Total (15000 - 3000 = 12000)
    const grandTotalElement = page.locator('.grand-total-text');
    await expect(grandTotalElement).toContainText(/12\.000/);
    
    // Input Payment Amount (Rp 50.000) and check Change (Rp 38.000)
    await page.getByLabel(/Received Cash/).fill('50000');
    const changeDueElement = page.locator('.change-due-text');
    await expect(changeDueElement).toContainText(/38\.000/);
    
    // Checkout Transaction
    await page.getByRole('button', { name: /Checkout/i }).click();
    
    // Assert receipt dialog visibility
    const receiptDialog = page.locator('.v-dialog');
    await expect(receiptDialog).toBeVisible();
    await expect(receiptDialog).toContainText('Transaction success');
    await expect(receiptDialog).toContainText('E2E Testing Apple');
    await expect(receiptDialog).toContainText('GRAND TOTAL');
    await expect(receiptDialog).toContainText('12.000');
    await expect(receiptDialog).toContainText('Change:');
    await expect(receiptDialog).toContainText('38.000');
    
    // Close receipt
    await page.getByRole('button', { name: 'Close' }).click();
    await expect(receiptDialog).not.toBeVisible();
  });
});
