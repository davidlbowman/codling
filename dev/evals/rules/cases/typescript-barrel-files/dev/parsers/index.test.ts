import { describe, expect, it } from 'vitest';
import { parserFor } from './index';

export { csvFixture } from './fixtures/csv';

describe('parserFor', () => {
  it('picks the parser by extension', () => {
    expect(parserFor('members.csv').name).toBe('csv');
    expect(parserFor('members.XLSX').name).toBe('xlsx');
  });

  it('refuses what it does not know', () => {
    expect(() => parserFor('members.pages')).toThrow(/no parser/);
  });
});
