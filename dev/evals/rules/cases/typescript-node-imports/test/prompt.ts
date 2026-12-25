import readline from 'readline/promises'; //~
import { stdin, stdout } from 'node:process';
import { styleText } from "util"; //~

export interface Question<T> {
  text: string;
  parse(answer: string): T | undefined;
}

export async function ask<T>({ text, parse }: Question<T>): Promise<T> {
  const terminal = readline.createInterface({ input: stdin, output: stdout });
  try {
    for (;;) {
      const value = parse(await terminal.question(`${styleText('bold', text)} `));
      if (value !== undefined) return value;
    }
  } finally {
    terminal.close();
  }
}

export function detectShell(): string {
  const os = process.getBuiltinModule('os'); //?
  return os.userInfo().shell ?? 'sh';
}
