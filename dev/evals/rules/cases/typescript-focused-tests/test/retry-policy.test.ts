import * as vitest from 'vitest';
import { delays } from './retry-policy';

const { expect } = vitest;
const check = vitest.test;

vitest.describe('delays', () => {
  check('doubles each time', () => {
    expect(delays({ tries: 4, base: 100 })).toEqual([100, 200, 400]);
  });

  check.only('stops at the cap', () => { //~
    expect(delays({ tries: 5, base: 100, cap: 300 })).toEqual([100, 200, 300, 300]);
  });

  vitest.it('is empty for one try', { retry: 2, only: true }, () => { //~
    expect(delays({ tries: 1, base: 100 })).toEqual([]);
  });

  vitest.it.concurrent('takes no negative base', () => {
    expect(() => delays({ tries: 2, base: -1 })).toThrow();
  });
});
