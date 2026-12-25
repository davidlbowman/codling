// in home
import { app } from 'electron';

const handlers = new Set<() => void>();

export const beforeExit = (handler: () => void) => {
  handlers.add(handler);
  return () => handlers.delete(handler);
};

export function leave(code: number): void {
  for (const handler of handlers) handler();
  if (process.versions.electron) app.exit(code);
  else process.exit(code);
}

process.on('SIGINT', () => leave(130));
process.on('unhandledRejection', (reason) => {
  console.error(reason);
  leave(1);
});
