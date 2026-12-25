import { fork } from 'node:child_process';
import { Worker, SHARE_ENV } from 'node:worker_threads';

type Settings = { concurrency: number; region: string };

export function startWorker(script: URL, { concurrency, region }: Settings): Worker {
  return new Worker(script, {
    env: { REGION: region, UV_THREADPOOL_SIZE: String(concurrency) },
    name: `worker-${region}`,
  });
}

export const startSharing = (script: URL) => new Worker(script, { env: SHARE_ENV });

export function startProcess(script: string, settings: Settings) {
  const getEnv = () => process.env; //~
  const { NODE_OPTIONS } = getEnv(); //?
  return fork(script, [], {
    env: { REGION: settings.region, NODE_OPTIONS },
    execArgv: process.execArgv,
  });
}
