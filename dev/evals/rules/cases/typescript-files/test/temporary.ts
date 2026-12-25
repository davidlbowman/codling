// in home
import { mkdtemp, rm, cp, glob } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export async function withCopy<T>(source: string, work: (copy: string) => Promise<T>): Promise<T> {
  const directory = await mkdtemp(join(tmpdir(), 'atlas-'));
  try {
    await cp(source, directory, { recursive: true });
    return await work(directory);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

export async function sourcesIn(directory: string): Promise<string[]> {
  const found: string[] = [];
  for await (const file of glob('**/*.ts', { cwd: directory })) found.push(file);
  return found.sort();
}
