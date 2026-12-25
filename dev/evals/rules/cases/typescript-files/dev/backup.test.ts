import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, expect, it } from 'vitest';
import { backUp } from './backup';

const directory = mkdtempSync(join(tmpdir(), 'backup-'));

afterAll(() => rmSync(directory, { recursive: true }));

it('copies a file next to it', async () => {
  const file = join(directory, 'songs.txt');
  writeFileSync(file, 'Autumn Leaves\n');
  await backUp(file);
  expect(readFileSync(`${file}.bak`, 'utf8')).toBe('Autumn Leaves\n');
});
