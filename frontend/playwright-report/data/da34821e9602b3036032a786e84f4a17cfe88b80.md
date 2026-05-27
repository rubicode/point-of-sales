# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: auth.setup.js >> authenticate
- Location: e2e/auth.setup.js:5:1

# Error details

```
Error: page.goto: net::ERR_CONNECTION_REFUSED at http://localhost:5173/auth/register
Call log:
  - navigating to "http://localhost:5173/auth/register", waiting until "load"

```

# Test source

```ts
  1  | import { test as setup, expect } from '@playwright/test';
  2  | 
  3  | const authFile = 'playwright/.auth/user.json';
  4  | 
  5  | setup('authenticate', async ({ page }) => {
> 6  |   await page.goto('/auth/register');
     |              ^ Error: page.goto: net::ERR_CONNECTION_REFUSED at http://localhost:5173/auth/register
  7  |   
  8  |   const uniqueEmail = `tester_${Date.now()}@pos.com`;
  9  |   
  10 |   await page.getByPlaceholder('e.g. Fresh Mart Grocery').fill('E2E Testing Grocery');
  11 |   await page.getByPlaceholder('Enter your name').fill('E2E Admin');
  12 |   await page.getByPlaceholder('Enter your email').fill(uniqueEmail);
  13 |   await page.getByPlaceholder('Enter a secure password').fill('password123');
  14 |   
  15 |   await page.getByRole('button', { name: 'Create Store & Account' }).click();
  16 |   
  17 |   // Wait for dashboard redirect
  18 |   await expect(page).toHaveURL('/', { timeout: 10000 });
  19 |   await expect(page.locator('h1')).toContainText('Dashboard Overview');
  20 |   
  21 |   // Save storage state containing token in localStorage and cookies
  22 |   await page.context().storageState({ path: authFile });
  23 | });
  24 | 
```