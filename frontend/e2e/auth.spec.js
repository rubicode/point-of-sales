import { test, expect } from '@playwright/test';

// Override global authenticated state to ensure we start in guest-only mode
test.use({ storageState: { cookies: [], origins: [] } });

test.describe('Authentication and Registration Flow', () => {
  test('should show validation errors on registration form', async ({ page }) => {
    await page.goto('/auth/register');
    
    // Check that submit button is disabled initially
    const submitBtn = page.getByRole('button', { name: 'Create Store & Account' });
    await expect(submitBtn).toBeDisabled();

    // Fill valid store name and name, but invalid email
    await page.getByPlaceholder('e.g. Fresh Mart Grocery').fill('My Test Mart');
    await page.getByPlaceholder('Enter your name').fill('John Tester');
    await page.getByPlaceholder('Enter your email').fill('invalid-email');
    await page.getByPlaceholder('Enter a secure password').fill('123'); // short password
    
    await expect(submitBtn).toBeDisabled();
  });

  test('should show error notification on failed login', async ({ page }) => {
    await page.goto('/auth/login');
    
    await page.getByPlaceholder('Enter your email').fill('nonexistent_user@pos.com');
    await page.getByPlaceholder('Enter your password').fill('wrongpassword123');
    await page.getByRole('button', { name: 'Sign In' }).click();

    // Verify error notification popup
    const toast = page.locator('.v-snackbar');
    await expect(toast).toBeVisible();
    await expect(toast).toContainText('Authentication failed');
  });
});
