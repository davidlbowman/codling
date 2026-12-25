import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { countdown } from './countdown';

beforeEach(() => {
  vi.useFakeTimers({ now: new Date('2026-12-31T23:59:50Z') });
});

afterEach(() => {
  vi.useRealTimers();
});

it('counts the seconds until midnight', () => {
  const midnight = new Date('2027-01-01T00:00:00Z');
  expect(countdown(new Date(), midnight)).toBe(10);
  vi.advanceTimersByTime(4_000);
  expect(countdown(new Date(Date.now()), midnight)).toBe(6);
});
