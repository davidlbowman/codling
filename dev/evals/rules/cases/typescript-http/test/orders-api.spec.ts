import { test, expect, request } from '@playwright/test';

test('takes an order', async ({ request }) => {
  const response = await request.post('/api/orders', { data: { sku: 'mug', quantity: 1 } });
  expect(response.status()).toBe(201);
});

test('needs a token', async () => {
  const context = await request.newContext({ extraHTTPHeaders: {} });
  const response = await context.get('/api/orders');
  expect(response.status()).toBe(401);
  await context.dispose();
});

test('answers plain requests too', async ({ baseURL }) => {
  const response = await fetch(new URL('/api/health', baseURL));
  expect(response.ok).toBe(true);
});
