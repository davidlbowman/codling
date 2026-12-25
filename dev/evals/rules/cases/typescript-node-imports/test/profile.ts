import { createRequire } from 'node:module';
import * as process from 'process'; //~

const require = createRequire(import.meta.url);

type Inspector = typeof import('inspector'); //~

export function startProfile(): (() => Promise<unknown>) | undefined {
  if (process.argv.includes('--profile') === false) return undefined;

  const { Session }: Inspector = require('inspector'); //~
  const session = new Session();
  session.connect();
  session.post('Profiler.enable');
  session.post('Profiler.start');

  return () =>
    new Promise((resolve, reject) => {
      session.post('Profiler.stop', (error, result) => {
        session.disconnect();
        if (error) reject(error);
        else resolve(result.profile);
      });
    });
}
