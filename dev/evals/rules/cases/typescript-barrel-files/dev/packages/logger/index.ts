import { createLogger } from './create-logger';

export { redact } from './redact'; //?
export type { LogLevel, LogRecord } from './types'; //?

const root = createLogger({ name: 'warehouse', level: 'info' });

export function loggerFor(area: string) {
  return root.child({ area });
}

export function setLevel(level: 'debug' | 'info' | 'warn') {
  root.level = level;
}

export default root;
