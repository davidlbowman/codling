// in home
import { spawn, type SpawnOptions } from 'node:child_process';
import { once } from 'node:events';

export class ProgramError extends Error {
  constructor(program: string, readonly code: number | null) {
    super(`${program} ended with ${code}`);
  }
}

export async function program(name: string, args: string[], options: SpawnOptions = {}) {
  const child = spawn(name, args, { ...options, shell: false });
  const [code] = (await once(child, 'close')) as [number | null];
  if (code !== 0) throw new ProgramError(name, code);
}

export const compress = (folder: string) => program('tar', ['-czf', `${folder}.tgz`, folder]);
export const hostName = async () => (await Bun.$`hostname`.text()).trim();
