import fs from 'node:fs';
import { pipeline } from 'node:stream/promises';
import { createGzip } from 'node:zlib';
import { Readable } from 'node:stream';

export interface Row {
  date: string;
  hours: number;
}

function* lines(rows: Iterable<Row>) {
  yield 'date,hours\n';
  for (const { date, hours } of rows) yield `${date},${hours}\n`;
}

export async function exportHours(rows: Iterable<Row>, file: string): Promise<number> {
  await pipeline(
    Readable.from(lines(rows)),
    createGzip(),
    fs.createWriteStream(file), //~
  );
  const { size } = await fs.promises.stat(file); //~
  return size;
}

export function latestExport(directory: string): string | undefined {
  return fs //~
    .readdirSync(directory)
    .filter((name) => name.endsWith('.csv.gz'))
    .sort()
    .at(-1);
}
