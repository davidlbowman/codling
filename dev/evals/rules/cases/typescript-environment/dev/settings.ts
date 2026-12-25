// in home
import { env } from 'node:process';
import { z } from 'zod';

const Settings = z.object({
  DATABASE_URL: z.url(),
  PORT: z.coerce.number().int().default(3000),
  LOG_LEVEL: z.enum(['debug', 'info', 'warn']).default('info'),
});

const parsed = Settings.safeParse(env);

if (!parsed.success) {
  const names = parsed.error.issues.map((issue) => issue.path.join('.'));
  throw new Error(`Check these settings: ${names.join(', ')}`);
}

export const settings = parsed.data;
export const isProduction = process.env.NODE_ENV === 'production';
