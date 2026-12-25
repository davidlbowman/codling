import { describe, expect, it, jest } from '@jest/globals';
import { greeting } from './greeting';

describe('greeting', () => {
  it('knows the time of day', () => {
    expect(greeting(new Date(2026, 4, 1, 8))).toBe('Good morning');
    expect(greeting(new Date(2026, 4, 1, 19))).toBe('Good evening');
  });

  it('is fast', () => {
    const start = performance.now();
    for (let i = 0; i < 1_000; i++) greeting(new Date());
    expect(performance.now() - start).toBeLessThan(50);
  });

  it('works with a mocked clock', () => {
    jest.spyOn(Date, 'now').mockReturnValue(0);
    expect(greeting(new Date(Date.now()))).toMatch(/^Good/);
  });
});
