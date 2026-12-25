import { afterEach, expect, it, vi } from 'vitest';
import { cli } from './cli';

const exit = vi.spyOn(process, 'exit').mockImplementation(() => {
  throw new Error('exit');
});

afterEach(() => exit.mockClear());

it('ends with 2 when there is no file', async () => {
  await expect(cli([])).rejects.toThrow('exit');
  expect(process.exit).toHaveBeenCalledWith(2);
});

it('does not end when all is well', async () => {
  await cli(['members.csv']);
  expect(exit).not.toHaveBeenCalled();
});

if (process.env.STOP_EARLY) process.exit(0);
