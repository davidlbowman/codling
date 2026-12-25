import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

export interface Note {
  name: string;
  text: string;
}

export class NoteStore {
  constructor(private readonly directory: string) {}

  async all(): Promise<Note[]> {
    const names = await readdir(this.directory); //~
    return Promise.all(names.filter((name) => name.endsWith('.md')).map((name) => this.read(name)));
  }

  async read(name: string): Promise<Note> {
    const text = await readFile(join(this.directory, name), 'utf8'); //~
    return { name, text };
  }

  async write({ name, text }: Note): Promise<void> {
    await mkdir(this.directory, { recursive: true }); //~
    await writeFile(join(this.directory, name), text); //~
  }
}
