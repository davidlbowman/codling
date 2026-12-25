import { execFileSync } from 'node:child_process';
import { expect, it, vi } from 'vitest';
import { zip } from './zip';

it('makes an archive that unzip can read', async () => {
  const file = await zip({ 'a.txt': 'hello', 'b/c.txt': 'world' });
  const listing = execFileSync('unzip', ['-Z1', file], { encoding: 'utf8' });
  expect(listing.trim().split('\n')).toEqual(['a.txt', 'b/c.txt']);
});

it('says what went wrong', async () => {
  const spawn = vi.fn();
  await expect(zip({}, { spawn })).rejects.toThrow('nothing to zip');
  expect(spawn).not.toHaveBeenCalled();
});
