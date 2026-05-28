import { test as setup, expect } from '@playwright/test';

const authFile = 'playwright/.auth/user.json';

setup('authenticate', async ({ page }) => {
  await page.goto('/auth/register');

  // Wait for the form to be fully loaded
  await page.waitForLoadState('networkidle');

  const uniqueEmail = `tester_${Date.now()}@pos.com`;

  // Use pressSequentially to trigger Vue reactivity (v-model input events)
  const storeNameField = page.getByPlaceholder('e.g. Fresh Mart Grocery');
  await storeNameField.click();
  await storeNameField.pressSequentially('E2E Testing Grocery', { delay: 30 });
  await storeNameField.press('Tab');

  const nameField = page.getByPlaceholder('Enter your name');
  await nameField.click();
  await nameField.pressSequentially('E2E Admin', { delay: 30 });
  await nameField.press('Tab');

  const emailField = page.getByPlaceholder('Enter your email');
  await emailField.click();
  await emailField.pressSequentially(uniqueEmail, { delay: 30 });
  await emailField.press('Tab');

  const passwordField = page.getByPlaceholder('Enter a secure password');
  await passwordField.click();
  await passwordField.pressSequentially('password123', { delay: 30 });
  await passwordField.press('Tab');

  // Wait for form to validate and button to be enabled
  const submitBtn = page.getByRole('button', { name: 'Create Store & Account' });
  await expect(submitBtn).toBeEnabled({ timeout: 5000 });

  await submitBtn.click();

  // Wait for dashboard redirect
  await expect(page).toHaveURL('/', { timeout: 15000 });
  await expect(page.locator('h1')).toContainText('Dashboard Overview');

  // Save storage state containing token in localStorage and cookies
  await page.context().storageState({ path: authFile });
});
