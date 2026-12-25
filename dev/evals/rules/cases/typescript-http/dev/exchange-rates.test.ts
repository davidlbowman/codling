import { afterEach, expect, it, vi } from 'vitest';
import { rate } from './exchange-rates';

afterEach(() => vi.unstubAllGlobals());

it('asks for the pair', async () => {
  const fetch = vi.fn(async () => Response.json({ rate: 1.08 }));
  vi.stubGlobal('fetch', fetch);
  expect(await rate('EUR', 'USD')).toBe(1.08);
  expect(fetch).toHaveBeenCalledOnce();
});

it('works with the real thing', { skip: !process.env.ONLINE }, async () => {
  const response = await fetch('https://rates.example.com/EUR/USD');
  expect(response.ok).toBe(true);
});
