import { EOL } from 'node:os';
import type { FileHandle } from 'node:fs/promises';

const { readFileSync, ...rest } = require('node:fs') as typeof import('node:fs');

export interface Release {
  version: string;
  notes: string[];
}

export const render = ({ version, notes }: Release) =>
  [`## ${version}`, '', ...notes.map((note) => `- ${note}`), ''].join(EOL);

export function prepend(file: string, release: Release): void {
  const before = readFileSync(file, 'utf8'); //~
  rest.writeFileSync(file, render(release) + EOL + before); //~
}

export async function versions(handle: FileHandle): Promise<string[]> {
  const found: string[] = [];
  for await (const line of handle.readLines()) { //~
    if (line.startsWith('## ')) found.push(line.slice(3).trim());
  }
  return found;
}
