import { describe, expect, it } from 'vitest';
import { taxFor } from './tax-rules';

const debugging = process.env.TAX_CASE;
const maybeOnly = debugging ? it.only : it; //?

const cases = [
  { name: 'books', category: 'book', rate: 0.07 },
  { name: 'laptops', category: 'computer', rate: 0.19 },
  { name: 'exports', category: 'export', rate: 0 },
];

describe('taxFor', () => {
  for (const { name, category, rate } of cases) {
    it(`taxes ${name} at ${rate * 100}%`, () => {
      expect(taxFor(category)).toBe(rate);
    });
  }

  maybeOnly('taxes what nobody listed at the full rate', () => {
    expect(taxFor('umbrella')).toBe(0.19);
  });
});
