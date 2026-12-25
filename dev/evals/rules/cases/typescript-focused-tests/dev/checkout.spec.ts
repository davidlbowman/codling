import { test, expect } from '@playwright/test';

test.describe('checkout as a guest', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/cart');
  });

  test('asks for an email address first', async ({ page }) => {
    await page.getByRole('button', { name: 'Check out' }).click();
    await expect(page.getByLabel('Email')).toBeFocused();
  });

  test.skip('remembers the address', async ({ page }) => {
    await expect(page.getByLabel('Street')).toHaveValue('Hafenstraße 12');
  });
});

test.describe.only('checkout with an account', () => { //~
  test('offers saved cards', async ({ page }) => {
    await page.goto('/checkout');
    await expect(page.getByRole('radio')).toHaveCount(2);
  });
});
