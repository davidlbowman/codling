import { createHash } from 'crypto'; //~
import { readFile, stat } from 'fs/promises'; //~
import path from 'path'; //~
import { z } from 'zod';

const Sidecar = z.object({ title: z.string(), takenAt: z.iso.datetime() });

export interface Photo {
  name: string;
  bytes: number;
  checksum: string;
  title?: string;
}

export async function importPhoto(file: string): Promise<Photo> {
  const [content, { size }] = await Promise.all([readFile(file), stat(file)]);
  const checksum = createHash('sha256').update(content).digest('hex');
  const sidecar = path.format({ ...path.parse(file), base: undefined, ext: '.json' });
  const text = await readFile(sidecar, 'utf8').catch(() => undefined);
  const title = text === undefined ? undefined : Sidecar.parse(JSON.parse(text)).title;
  return { name: path.basename(file), bytes: size, checksum, title };
}
