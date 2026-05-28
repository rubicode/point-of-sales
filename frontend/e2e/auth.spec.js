import { test, expect } from '@playwright/test';

// Override global authenticated state to ensure we start in guest-only mode
test.use({ storageState: { cookies: [], origins: [] } });

test.describe('Authentication and Registration Flow', () => {
  test('should show validation errors on registration form', async ({ page }) => {
    await page.goto('/auth/register');
    await page.waitForLoadState('networkidle');

    // Check that submit button is disabled initially
    const submitBtn = page.getByRole('button', { name: 'Create Store & Account' });
    await expect(submitBtn).toBeDisabled();

    // Fill valid store name and name, but invalid email format
    const storeNameField = page.getByPlaceholder('e.g. Fresh Mart Grocery');
    await storeNameField.click();
    await storeNameField.pressSequentially('My Test Mart', { delay: 20 });
    await storeNameField.press('Tab');

    const nameField = page.getByPlaceholder('Enter your name');
    await nameField.click();
    await nameField.pressSequentially('John Tester', { delay: 20 });
    await nameField.press('Tab');

    // Invalid email - should keep button disabled
    const emailField = page.getByPlaceholder('Enter your email');
    await emailField.click();
    await emailField.pressSequentially('invalid-email', { delay: 20 });
    await emailField.press('Tab');

    // Too-short password - should keep button disabled
    const passwordField = page.getByPlaceholder('Enter a secure password');
    await passwordField.click();
    await passwordField.pressSequentially('123', { delay: 20 });
    await passwordField.press('Tab');

    await expect(submitBtn).toBeDisabled();
  });

  test('should show error notification on failed login', async ({ page }) => {
    await page.goto('/auth/login');
    await page.waitForLoadState('networkidle');

    const emailField = page.getByPlaceholder('Enter your email');
    await emailField.click();
    await emailField.pressSequentially('nonexistent_user@pos.com', { delay: 20 });

    const passwordField = page.getByPlaceholder('Enter your password');
    await passwordField.click();
    await passwordField.pressSequentially('wrongpassword123', { delay: 20 });

    await page.getByRole('button', { name: 'Sign In' }).click();

    // Verify error notification popup
    const toast = page.locator('.v-snackbar');
    await expect(toast).toBeVisible({ timeout: 8000 });
    await expect(toast).toContainText('Authentication failed');
  });
});
