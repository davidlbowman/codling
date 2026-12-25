import { execa, $ } from 'execa';
import { exec as shell } from 'node:child_process';

export type Language = 'rust' | 'go' | 'python';

const commands: Record<Language, [string, ...string[]]> = {
  rust: ['rustfmt', '--edition', '2024'],
  go: ['gofmt'],
  python: ['ruff', 'format', '-'],
};

export async function format(code: string, language: Language): Promise<string> {
  const [program, ...args] = commands[language];
  const { stdout } = await execa(program, args, { input: code, reject: false }); //~
  return stdout || code;
}

export const version = async (language: Language) => {
  const { stdout } = await $`${commands[language][0]} --version`; //~
  return stdout;
};

export function openFolder(folder: string, done: (error: Error | null) => void): void {
  shell(`xdg-open ${JSON.stringify(folder)}`, done); //~
}
