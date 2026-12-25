import { describe, expect, it } from 'vitest';
import { cartTotal } from './cart-total';

describe('cartTotal', () => {
  it('is zero for an empty cart', () => {
    expect(cartTotal([])).toBe(0);
  });

  it.only('adds up lines', () => { //~
    expect(
      cartTotal([
        { sku: 'mug', cents: 1200, quantity: 2 },
        { sku: 'tea', cents: 650, quantity: 1 },
      ]),
    ).toBe(3050);
  });

  it('ignores lines with no quantity', () => {
    expect(cartTotal([{ sku: 'mug', cents: 1200, quantity: 0 }])).toBe(0);
  });
});
