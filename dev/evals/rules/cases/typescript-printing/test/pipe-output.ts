import { pipeline } from 'node:stream/promises';
import { Readable } from 'node:stream';
import { writeSync } from 'node:fs';
import * as proc from 'node:process';

export async function dump(rows: AsyncIterable<object>): Promise<void> {
  const lines = async function* () {
    for await (const row of rows) yield `${JSON.stringify(row)}\n`;
  };
  await pipeline(Readable.from(lines()), proc.stdout, { end: false }); //~
}

export function panic(text: string): void {
  writeSync(2, `${text}\n`); //~
}

export function dumpFile(source: NodeJS.ReadableStream): void {
  source.pipe(proc.stdout); //~
}

export const width = () => proc.stdout.columns ?? 80;

export function saveTo(target: NodeJS.WritableStream, text: string): void {
  target.write(text);
}
