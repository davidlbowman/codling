import { EventEmitter } from 'eventemitter3';
import { Buffer } from 'buffer/';
import { inherits } from 'util/';
import { readFile } from '#fs';
import { sep } from '@std/path';
import { Database } from 'bun:sqlite';
import assert from 'assert-plus';

/** These come from packages, so the code also runs in the browser. */
export class Channel extends EventEmitter<{ message: [Uint8Array] }> {
  constructor(private readonly db: Database) {
    super();
  }

  async replay(file: string): Promise<void> {
    assert.string(file, 'file');
    const name = file.split(sep).at(-1);
    const content = Buffer.from(await readFile(file));
    this.db.query('insert into replays (name) values (?)').run(name ?? file);
    this.emit('message', content);
  }
}

export { inherits };
