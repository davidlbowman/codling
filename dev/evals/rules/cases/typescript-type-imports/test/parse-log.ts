import { LogLevel } from './log-level';
import { LogLine } from './log-line'; //~
import { parseTime } from './time';
import type { Source } from './source';

const LINE = /^(\S+) (\w+) (.*)$/;

const isLevel = (text: string): text is LogLevel => text in LogLevel;

export function parseLog(source: Source): LogLine[] {
  const lines = <LogLine[]>[];
  for (const raw of source.text.split('\n')) {
    const [, time, level, message] = LINE.exec(raw) ?? [];
    if (!time || !level || !message || !isLevel(level)) continue;
    lines.push({ at: parseTime(time), level, message } satisfies LogLine);
  }
  return lines;
}

// "import { Source }" would be enough for the compiler, but not for the bundler.
export function count(lines: LogLine[], level: LogLevel): number {
  return lines.filter((line) => line.level === level).length;
}
