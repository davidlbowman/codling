import { gzipSync } from 'zlib';
import { mkdtemp, writeFile } from 'fs/promises';
import { tmpdir } from 'os';
import { join } from 'path';
import { expect, test, vi } from 'vitest';
import { unzip } from './unzip';

vi.mock('child_process');

test('unpacks a compressed export', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'unzip-'));
  const file = join(directory, 'members.csv.gz');
  await writeFile(file, gzipSync('id,name\n1,Ada\n'));
  expect(await unzip(file)).toBe('id,name\n1,Ada\n');
});

test('says which file is broken', async () => {
  await expect(unzip('/nowhere/members.csv.gz')).rejects.toThrow('members.csv.gz');
});
