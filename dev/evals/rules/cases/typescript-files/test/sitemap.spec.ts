import { readFile, rm } from 'node:fs/promises';
import { test, expect } from '@playwright/test';

test('downloads the sitemap', async ({ page }, info) => {
  await page.goto('/admin');
  const downloading = page.waitForEvent('download');
  await page.getByRole('link', { name: 'Sitemap' }).click();
  const download = await downloading;
  const file = info.outputPath('sitemap.xml');
  await download.saveAs(file);
  expect(await readFile(file, 'utf8')).toContain('<urlset');
  await rm(file);
});

test('has no download for guests', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('link', { name: 'Sitemap' })).toHaveCount(0);
});
