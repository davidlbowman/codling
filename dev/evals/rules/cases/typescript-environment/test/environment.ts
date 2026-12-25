// in home
import { createEnv } from '@t3-oss/env-core';
import { z } from 'zod';

export const env = createEnv({
  server: {
    STRIPE_KEY: z.string().startsWith('sk_'),
    SENTRY_DSN: z.url().optional(),
  },
  clientPrefix: 'PUBLIC_',
  client: {
    PUBLIC_NAME: z.string().min(1),
  },
  runtimeEnv: process.env,
  emptyStringAsUndefined: true,
});

export function override(name: string, value: string): () => void {
  const before = process.env[name];
  process.env[name] = value;
  return () => {
    if (before === undefined) delete process.env[name];
    else process.env[name] = before;
  };
}
