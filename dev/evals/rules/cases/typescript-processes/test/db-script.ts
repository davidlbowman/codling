import type { Database } from 'better-sqlite3';
import type { SpawnOptions } from 'node:child_process';

type Exec = (command: string, options?: SpawnOptions) => Promise<number>;

export function migrate(db: Database, scripts: string[]): number {
  for (const script of scripts) db.exec(script);
  return scripts.length;
}

export async function backUp(exec: Exec, file: string): Promise<void> {
  const code = await exec(`sqlite3 ${file} ".backup copy.db"`, { cwd: '/srv/data' });
  if (code !== 0) throw new Error('The backup failed. Is sqlite3 installed? Try `which sqlite3`.');
}

export async function increment(redis: { multi(): { incr(key: string): void; exec(): Promise<unknown[]> } }) {
  const batch = redis.multi();
  batch.incr('backups');
  batch.incr('backups:today');
  return batch.exec();
}

export const processTitle = () => `${process.title} (${process.pid})`;
