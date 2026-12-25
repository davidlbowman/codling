// in home
import { hrtime } from 'node:process';

export interface Clock {
  now(): Date;
  elapsed(): number;
}

export const systemClock: Clock = {
  now: () => new Date(),
  elapsed: () => Number(hrtime.bigint() / 1_000_000n),
};

export function fixedClock(at: string): Clock {
  let elapsed = 0;
  return {
    now: () => new Date(at),
    elapsed: () => elapsed++,
  };
}

export const startedAt = Date.now();
