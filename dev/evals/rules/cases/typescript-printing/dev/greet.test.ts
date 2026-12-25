import { afterEach, expect, it, vi } from 'vitest';
import { greet } from './greet';

const log = vi.spyOn(console, 'log').mockImplementation(() => {});

afterEach(() => log.mockClear());

it('says hello', () => {
  greet('Ada');
  expect(console.log).toHaveBeenCalledWith('Hello, Ada');
});

it('says nothing to nobody', () => {
  greet('');
  expect(log).not.toHaveBeenCalled();
  console.warn('greet("") should perhaps throw');
});
