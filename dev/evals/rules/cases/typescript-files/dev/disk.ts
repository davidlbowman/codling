// in home
import * as fs from 'node:fs/promises';
import { createWriteStream, existsSync } from 'node:fs';
import { dirname } from 'node:path';

export interface Disk {
  read(file: string): Promise<string | undefined>;
  write(file: string, text: string): Promise<void>;
}

export const disk: Disk = {
  async read(file) {
    return existsSync(file) ? fs.readFile(file, 'utf8') : undefined;
  },
  async write(file, text) {
    await fs.mkdir(dirname(file), { recursive: true });
    await fs.writeFile(`${file}.new`, text);
    await fs.rename(`${file}.new`, file);
  },
};

export const appendTo = (file: string) => createWriteStream(file, { flags: 'a' });
