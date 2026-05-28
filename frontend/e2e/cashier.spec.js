import { test, expect } from '@playwright/test';

test.describe('POS Cashier Operations & Catalog Integration E2E', () => {
  test('should create product, restock, checkout via Cashier, and verify invoice receipt', async ({ page }) => {
    // 1. Create a Product
    await page.goto('/products');
    await page.waitForLoadState('networkidle');

    await page.getByRole('button', { name: 'Add Product' }).click();

    // Wait for dialog to open
    await expect(page.locator('.v-dialog')).toBeVisible();

    // Use pressSequentially to trigger Vue v-model reactivity
    const productNameField = page.getByLabel('Product Name');
    await productNameField.click();
    await productNameField.pressSequentially('E2E Testing Apple', { delay: 30 });

    const skuField = page.getByLabel('SKU Code');
    await skuField.click();
    await skuField.pressSequentially('E2E-APPLE-001', { delay: 30 });

    const purchasePriceField = page.getByLabel('Purchase Price');
    await purchasePriceField.click();
    await purchasePriceField.pressSequentially('8000', { delay: 30 });

    const sellingPriceField = page.getByLabel('Selling Price');
    await sellingPriceField.click();
    await sellingPriceField.pressSequentially('15000', { delay: 30 });

    const minStockField = page.getByLabel('Minimum Stock Threshold');
    await minStockField.click();
    await minStockField.pressSequentially('5', { delay: 30 });

    await page.getByRole('button', { name: 'Save' }).click();

    await expect(page.getByText('Product created successfully!')).toBeVisible({ timeout: 10000 });

    // 2. Adjust Stock (Restock)
    await page.goto('/inventory');
    await page.waitForLoadState('networkidle');

    await page.getByRole('button', { name: 'Adjust Stock' }).first().click();

    // Wait for dialog
    await expect(page.locator('.v-dialog')).toBeVisible();

    // Choose product from v-select inside dialog (Select Product listbox)
    await page.locator('.v-dialog .v-select').first().click();
    const productListbox = page.getByRole('listbox', { name: 'Select Product' });
    await expect(productListbox).toBeVisible({ timeout: 5000 });
    await productListbox.locator('.v-list-item').filter({ hasText: 'E2E Testing Apple' }).first().click();

    // Adjust quantity
    const quantityField = page.getByPlaceholder('e.g. 10');
    await quantityField.click();
    await quantityField.pressSequentially('25', { delay: 30 });

    const notesField = page.getByLabel('Notes / Reason');
    await notesField.click();
    await notesField.pressSequentially('E2E seeding stock', { delay: 30 });

    await page.getByRole('button', { name: 'Submit' }).click();
    await expect(page.getByText('Stock adjusted successfully!')).toBeVisible({ timeout: 10000 });

    // 3. Cashier Workspace Checkout
    await page.goto('/cashier');
    await page.waitForLoadState('networkidle');

    // Search product in barcode/SKU input box
    const barcodeInput = page.getByPlaceholder('Scan barcode or type SKU...');
    await barcodeInput.click();
    await barcodeInput.pressSequentially('E2E-APPLE-001', { delay: 30 });
    await barcodeInput.press('Enter');

    // Assert cart contains the product
    const cartItem = page.locator('.cart-item-row').first();
    await expect(cartItem).toContainText('E2E Testing Apple', { timeout: 8000 });
    await expect(cartItem).toContainText(/15\.000/);

    // Apply Discount
    const discountField = page.getByLabel(/Discount/);
    await discountField.click();
    await discountField.pressSequentially('3000', { delay: 30 });

    // Validate Grand Total (15000 - 3000 = 12000)
    const grandTotalElement = page.locator('.grand-total-text');
    await expect(grandTotalElement).toContainText(/12\.000/, { timeout: 5000 });

    // Input Payment Amount (Rp 50.000) and check Change (Rp 38.000)
    const cashField = page.getByLabel(/Received Cash/);
    await cashField.click();
    await cashField.pressSequentially('50000', { delay: 30 });
    const changeDueElement = page.locator('.change-due-text');
    await expect(changeDueElement).toContainText(/38\.000/, { timeout: 5000 });

    // Checkout Transaction
    await page.getByRole('button', { name: /Checkout/i }).click();

    // Assert receipt dialog visibility
    const receiptDialog = page.locator('.v-dialog');
    await expect(receiptDialog).toBeVisible({ timeout: 10000 });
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
