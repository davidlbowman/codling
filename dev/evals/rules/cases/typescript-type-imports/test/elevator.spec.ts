import { test, expect, Page, Locator } from '@playwright/test';
import { Floor } from '../src/floor';

class ElevatorPanel {
  readonly display: Locator;

  constructor(private readonly page: Page) {
    this.display = page.getByRole('status');
  }

  async call(floor: Floor) {
    await this.page.getByRole('button', { name: `Floor ${floor}` }).click();
  }
}

test('goes where it is called', async ({ page }) => {
  await page.goto('/panel');
  const panel = new ElevatorPanel(page);
  await panel.call(3);
  await expect(panel.display).toHaveText('3');
});
