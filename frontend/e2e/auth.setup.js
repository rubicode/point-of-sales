import { test as setup, expect } from '@playwright/test';

const authFile = 'playwright/.auth/user.json';

setup('authenticate', async ({ page }) => {
  await page.goto('/auth/register');
  
  const uniqueEmail = `tester_${Date.now()}@pos.com`;
  
  await page.getByPlaceholder('e.g. Fresh Mart Grocery').fill('E2E Testing Grocery');
  await page.getByPlaceholder('Enter your name').fill('E2E Admin');
  await page.getByPlaceholder('Enter your email').fill(uniqueEmail);
  await page.getByPlaceholder('Enter a secure password').fill('password123');
  
  await page.getByRole('button', { name: 'Create Store & Account' }).click();
  
  // Wait for dashboard redirect
  await expect(page).toHaveURL('/', { timeout: 10000 });
  await expect(page.locator('h1')).toContainText('Dashboard Overview');
  
  // Save storage state containing token in localStorage and cookies
  await page.context().storageState({ path: authFile });
});
