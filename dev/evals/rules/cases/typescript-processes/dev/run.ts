// in home
import { spawn } from 'node:child_process';
import { execa } from 'execa';

const allowed = new Set(['git', 'tar', 'ffmpeg']);

export async function run(program: string, args: string[], cwd?: string): Promise<string> {
  if (!allowed.has(program)) throw new Error(`${program} may not be started`);
  const { stdout } = await execa(program, args, { cwd, timeout: 60_000 });
  return stdout;
}

export function start(program: string, args: string[]) {
  if (!allowed.has(program)) throw new Error(`${program} may not be started`);
  return spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'] });
}
