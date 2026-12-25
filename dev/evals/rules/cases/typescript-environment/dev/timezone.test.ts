import { afterEach, expect, it, vi } from 'vitest';
import { localMidnight } from './timezone';

const before = process.env.TZ;

afterEach(() => {
  process.env.TZ = before;
  vi.unstubAllEnvs();
});

it('uses the zone of the shop', () => {
  process.env.TZ = 'Asia/Tokyo';
  expect(localMidnight('2026-02-01').toISOString()).toBe('2026-01-31T15:00:00.000Z');
});

it('works without a zone', () => {
  vi.stubEnv('TZ', undefined);
  expect(localMidnight('2026-02-01')).toBeInstanceOf(Date);
});
