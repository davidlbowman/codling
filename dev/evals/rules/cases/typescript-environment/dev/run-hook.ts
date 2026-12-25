import { spawn } from 'node:child_process';
import { env, platform } from 'node:process';

export interface Hook {
  command: string;
  variables: Record<string, string>;
}

const shell = platform === 'win32' ? 'cmd' : (env.SHELL ?? '/bin/sh'); //~

export function runHook({ command, variables }: Hook, cwd: string): Promise<number | null> {
  const child = spawn(shell, ['-c', command], {
    cwd,
    stdio: 'inherit',
    env: { ...env, ...variables }, //~
  });
  return new Promise((resolve, reject) => {
    child.on('error', reject);
    child.on('close', resolve);
  });
}
