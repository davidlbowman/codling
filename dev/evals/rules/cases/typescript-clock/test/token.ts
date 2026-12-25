import jwt from 'jsonwebtoken';

interface Claims {
  sub: string;
  scopes: string[];
  exp?: number;
}

export function issue(user: string, scopes: string[], secret: string): string {
  return jwt.sign({ sub: user, scopes }, secret, { expiresIn: '15m' }); //?
}

export function secondsLeft(claims: Claims): number {
  return (claims.exp ?? 0) - Math.floor(new Date().getTime() / 1000); //~
}

export const isFresh = (claims: Claims, now: () => number) => (claims.exp ?? 0) * 1000 > now();

export function schedule(claims: Claims, renew: () => void): ReturnType<typeof setTimeout> {
  const [seconds] = process.hrtime(); //~
  const jitter = seconds % 5;
  return setTimeout(renew, Math.max(0, secondsLeft(claims) - 30 - jitter) * 1000);
}
