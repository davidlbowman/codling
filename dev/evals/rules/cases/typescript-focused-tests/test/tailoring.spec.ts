import { Garment, Tailor } from '../src/tailoring';

describe('Tailor', () => {
  let tailor: Tailor;
  let jacket: Garment;

  beforeEach(() => {
    tailor = new Tailor({ allowance: 1.5 });
    jacket = new Garment('jacket', { chest: 104 });
  });

  it('can fit a jacket', () => {
    tailor.fit(jacket, { chest: 100 });
    expect(jacket.measurements.chest).toBe(101.5);
  });

  it('refuses a second fit', () => {
    tailor.fit(jacket, { chest: 100 });
    expect(() => tailor.fit(jacket, { chest: 99 })).toThrowError(/already/);
  });

  xdescribe('trousers', () => {
    it('describes the fit as "slim only"', () => {
      expect(tailor.describe('trousers')).toContain('slim only');
    });
  });
});
