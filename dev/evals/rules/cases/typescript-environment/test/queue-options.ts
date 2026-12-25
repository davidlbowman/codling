import { cleanEnv, num, str } from 'envalid';
import type { WorkerOptions } from 'bullmq';

const env = cleanEnv(process.env, { //~
  REDIS_HOST: str({ default: 'localhost' }),
  REDIS_PORT: num({ default: 6379 }),
  WORKERS: num({ default: 2 }),
});

export const connection = { host: env.REDIS_HOST, port: env.REDIS_PORT }; //?

export function workerOptions(kind: 'mail' | 'pdf'): WorkerOptions {
  return {
    connection,
    concurrency: kind === 'pdf' ? 1 : env.WORKERS, //?
    removeOnComplete: { count: 500 },
  };
}

export const jobOptions = {
  attempts: 5,
  backoff: { type: 'exponential', delay: 2_000 },
} as const;
