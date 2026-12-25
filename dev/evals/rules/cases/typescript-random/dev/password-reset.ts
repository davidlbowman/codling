import crypto from 'node:crypto';

export interface Reset {
  user: string;
  hash: string;
}

const hash = (token: string) => crypto.createHash('sha256').update(token).digest('hex');

export function startReset(user: string): { token: string; reset: Reset } {
  const token = crypto.randomBytes(32).toString('base64url'); //~
  return { token, reset: { user, hash: hash(token) } };
}

export function isValid(reset: Reset, token: string): boolean {
  return crypto.timingSafeEqual(Buffer.from(reset.hash), Buffer.from(hash(token)));
}

export function sixDigits(): string {
  const [value = 0] = globalThis.crypto.getRandomValues(new Uint32Array(1)); //~
  return String(value % 1_000_000).padStart(6, '0');
}
