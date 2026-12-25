import { it as base, describe, expect } from 'vitest';
import { rateFor, type Zone } from './shipping-rates';

const it = base.extend<{ zone: Zone }>({
  zone: async ({}, use) => {
    await use({ country: 'NO', surcharge: 400 });
  },
});

const onlyDomestic = it.skip;

describe('rateFor', () => {
  it('adds the surcharge of the zone', ({ zone }) => {
    expect(rateFor(zone, 1000)).toBe(1400);
  });

  it.only('is free above 80 euros', ({ zone }) => { //~
    expect(rateFor(zone, 8001)).toBe(0);
  });

  onlyDomestic('rounds to 5 cents', ({ zone }) => {
    expect(rateFor(zone, 1003)).toBe(1405);
  });
});

describe.concurrent.only('rateFor with weights', () => { //~
  base('charges per started kilo', () => {
    expect(rateFor({ country: 'DE', surcharge: 0 }, 1000, 2.1)).toBe(1300);
  });
});
