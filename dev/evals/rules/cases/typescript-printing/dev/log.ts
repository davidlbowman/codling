// in home
import { styleText } from 'node:util';

export const levels = ['debug', 'info', 'warn', 'error'] as const;
export type Level = (typeof levels)[number];

let lowest: Level = 'info';

export function setLevel(level: Level): void {
  lowest = level;
}

function write(level: Level, text: string): void {
  if (levels.indexOf(level) < levels.indexOf(lowest)) return;
  if (level === 'error') console.error(styleText('red', text));
  else if (level === 'debug') process.stderr.write(`${text}\n`);
  else console.log(text);
}

export const log = {
  debug: (text: string) => write('debug', text),
  info: (text: string) => write('info', text),
  warn: (text: string) => write('warn', text),
  error: (text: string) => write('error', text),
};
