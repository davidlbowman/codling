import { describe, expect, it } from 'vitest';
import { Quote } from './quote';
import { PriceFeed, PriceFeedOptions } from './price-feed';

const options: PriceFeedOptions = { symbols: ['WHEAT', 'OATS'], every: 1_000 };

const quote = (symbol: string, price: number): Quote => ({ symbol, price, at: 0 });

describe('PriceFeed', () => {
  it('keeps the latest quote', () => {
    const feed = new PriceFeed(options);
    feed.receive(quote('OATS', 312));
    feed.receive(quote('OATS', 315));
    expect(feed.latest('OATS')).toEqual(quote('OATS', 315));
  });

  it('ignores what nobody asked for', () => {
    const feed = new PriceFeed(options);
    feed.receive(quote('RYE', 200));
    expect(feed.latest('RYE')).toBeUndefined();
  });
});
