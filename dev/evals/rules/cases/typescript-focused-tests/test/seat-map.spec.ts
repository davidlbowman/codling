import { test as base, expect } from '@playwright/test';

type Fixtures = { hall: string };

const seatTest = base.extend<Fixtures>({
  hall: async ({ page }, use) => {
    await page.goto('/halls/large');
    await use('large');
  },
});

seatTest('shows all rows', async ({ page, hall }) => {
  await expect(page.getByTestId(`${hall}-row`)).toHaveCount(24);
});

seatTest.only('blocks a taken seat', async ({ page }) => { //~
  await expect(page.getByLabel('Row 3, seat 7')).toBeDisabled();
});

seatTest.fixme('zooms with two fingers', async ({ page }) => {
  await page.touchscreen.tap(100, 100);
});

seatTest.describe.serial.only('booking', () => { //~
  seatTest('holds the seat', async ({ page }) => {
    await page.getByLabel('Row 5, seat 1').click();
    await expect(page.getByText('Held for 10 minutes')).toBeVisible();
  });
});
