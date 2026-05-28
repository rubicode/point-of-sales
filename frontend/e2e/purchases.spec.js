import { test, expect } from '@playwright/test';

test.describe('Purchases Management E2E', () => {
  test('should create, view details, receive, and cancel a purchase order successfully', async ({ page }) => {
    const timestamp = Date.now();
    const supplierName = `E2E Supplier ${timestamp}`;
    const supplierEmail = `vendor_${timestamp}@e2e.com`;
    const productName = `E2E Product ${timestamp}`;
    const productSku = `E2E-PROD-${timestamp}`;

    // 1. Create a Supplier first
    await page.goto('/suppliers');
    await page.waitForLoadState('networkidle');

    await page.getByRole('button', { name: 'Add Supplier' }).click();
    await expect(page.locator('.v-dialog')).toBeVisible();

    const supplierNameField = page.getByLabel('Supplier Name');
    await supplierNameField.click();
    await supplierNameField.pressSequentially(supplierName, { delay: 30 });

    const contactNameField = page.getByLabel('Contact Name');
    await contactNameField.click();
    await contactNameField.pressSequentially('John Doe', { delay: 30 });

    const phoneField = page.getByLabel('Phone Number');
    await phoneField.click();
    await phoneField.pressSequentially('08123456789', { delay: 30 });

    const emailField = page.getByLabel('Email Address');
    await emailField.click();
    await emailField.pressSequentially(supplierEmail, { delay: 30 });

    await page.getByRole('button', { name: 'Save' }).click();
    await expect(page.getByText('Supplier created successfully!')).toBeVisible({ timeout: 10000 });

    // 2. Create a Product associated with that Supplier
    await page.goto('/products');
    await page.waitForLoadState('networkidle');

    await page.getByRole('button', { name: 'Add Product' }).click();
    await expect(page.locator('.v-dialog')).toBeVisible();

    const productNameField = page.getByLabel('Product Name');
    await productNameField.click();
    await productNameField.pressSequentially(productName, { delay: 30 });

    const skuField = page.getByLabel('SKU Code');
    await skuField.click();
    await skuField.pressSequentially(productSku, { delay: 30 });

    const purchasePriceField = page.getByLabel('Purchase Price');
    await purchasePriceField.click();
    await purchasePriceField.pressSequentially('5000', { delay: 30 });

    const sellingPriceField = page.getByLabel('Selling Price');
    await sellingPriceField.click();
    await sellingPriceField.pressSequentially('8000', { delay: 30 });

    const minStockField = page.getByLabel('Minimum Stock Threshold');
    await minStockField.click();
    await minStockField.pressSequentially('5', { delay: 30 });

    // Select Supplier from dropdown in product dialog
    await page.locator('.v-dialog .v-select').nth(1).click(); // Category is first, Supplier is second
    await page.waitForTimeout(500);
    const prodSupplierOption = page.locator('.v-overlay-container:visible .v-list-item').filter({ hasText: supplierName }).first();
    await expect(prodSupplierOption).toBeVisible({ timeout: 5000 });
    await prodSupplierOption.click();

    await page.getByRole('button', { name: 'Save' }).click();
    await expect(page.getByText('Product created successfully!')).toBeVisible({ timeout: 10000 });

    // 3. Navigate to Purchases and Create Purchase Order
    await page.goto('/purchases');
    await page.waitForLoadState('networkidle');

    await page.getByRole('button', { name: 'New Purchase Order' }).first().click();
    await expect(page.locator('.v-dialog')).toBeVisible();

    // Select Supplier (first select in the dialog)
    await page.locator('.v-dialog .v-select').first().click();
    await page.waitForTimeout(500);
    const supplierOption = page.locator('.v-overlay-container:visible .v-list-item').filter({ hasText: supplierName }).first();
    await expect(supplierOption).toBeVisible({ timeout: 5000 });
    await supplierOption.click();

    // Select Status "Draft (Pending)"
    await page.locator('.v-dialog .v-select').nth(1).click();
    await page.waitForTimeout(500);
    const statusOption = page.locator('.v-overlay-container:visible .v-list-item').filter({ hasText: /Draft/i }).first();
    await expect(statusOption).toBeVisible({ timeout: 5000 });
    await statusOption.click();

    // Select Product in Autocomplete
    const productInput = page.getByLabel('Search Product');
    await productInput.click();
    await page.waitForTimeout(500);
    const productOption = page.locator('.v-overlay-container:visible .v-list-item').filter({ hasText: productName }).first();
    await expect(productOption).toBeVisible({ timeout: 5000 });
    await productOption.click();

    // Enter Cost Price (clear first)
    const costField = page.getByLabel('Unit Cost Price');
    await costField.click({ clickCount: 3 });
    await costField.press('Backspace');
    await costField.pressSequentially('5000', { delay: 30 });

    // Enter Quantity (clear first)
    const qtyField = page.getByLabel('Quantity');
    await qtyField.click({ clickCount: 3 });
    await qtyField.press('Backspace');
    await qtyField.pressSequentially('10', { delay: 30 });

    // Click Add
    await page.getByRole('button', { name: 'Add' }).click();

    // Assert line item was added
    const lineItemRow = page.locator('.v-dialog .v-table tbody tr').first();
    await expect(lineItemRow).toBeVisible();
    await expect(lineItemRow).toContainText('10');

    // Submit Purchase Order
    await page.getByRole('button', { name: 'Create PO' }).click();

    // Assert notification
    const toast = page.locator('.v-snackbar');
    await expect(toast).toBeVisible({ timeout: 10000 });
    await expect(toast).toContainText('Purchase Order created successfully!');

    // Wait for table to load
    await page.waitForTimeout(1000);

    // Assert PO is in list with pending status
    const firstRow = page.locator('tbody tr').first();
    await expect(firstRow).toContainText(/pending/i, { timeout: 8000 });

    // 4. View details
    await firstRow.getByRole('button', { name: 'Details' }).click();
    await expect(page.locator('.v-dialog')).toBeVisible();

    // Assert items in details dialog
    await expect(page.locator('.v-dialog .v-table')).toBeVisible();

    // 5. Mark as Received
    await page.getByRole('button', { name: 'Mark as Received' }).click();
    // Confirm status transition dialog
    await page.waitForTimeout(500);
    await page.getByRole('button', { name: 'Confirm' }).click();

    // Assert status updated toast
    await expect(toast).toBeVisible({ timeout: 10000 });
    await expect(toast).toContainText('status updated to Received!');

    // Assert detail dialog chip is updated
    await expect(page.locator('.v-dialog .v-chip').first()).toContainText(/Received/i);

    // 6. Cancel/Reverse completed PO
    await page.getByRole('button', { name: 'Cancel/Reverse PO' }).click();
    // Confirm status transition dialog
    await page.waitForTimeout(500);
    await page.getByRole('button', { name: 'Confirm' }).click();

    // Assert status cancelled toast
    await expect(toast).toBeVisible({ timeout: 10000 });
    await expect(toast).toContainText('status updated to Cancelled!');

    // Assert detail dialog chip is updated to Cancelled
    await expect(page.locator('.v-dialog .v-chip').first()).toContainText(/Cancelled/i);

    // Close details
    await page.getByRole('button', { name: 'Close' }).click();
  });
});
