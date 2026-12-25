import { extname, posix } from 'node:path';
import { fileURLToPath } from 'node:url';

export interface Bucket {
  exists(name: string): Promise<boolean>;
  createReadStream(name: string): ReadableStream<Uint8Array>;
  unlink(name: string): Promise<void>;
}

export async function freeName(bucket: Bucket, wanted: string): Promise<string> {
  const extension = extname(wanted);
  const stem = wanted.slice(0, wanted.length - extension.length);
  let name = wanted;
  for (let i = 2; await bucket.exists(name); i++) name = `${stem}-${i}${extension}`;
  return name;
}

export async function move(bucket: Bucket, from: string, send: (body: ReadableStream) => Promise<void>) {
  await send(bucket.createReadStream(from));
  await bucket.unlink(from);
}

export const here = () => posix.dirname(fileURLToPath(import.meta.url));
