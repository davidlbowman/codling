import { performance as perf } from 'node:perf_hooks';
import { hrtime } from 'node:process';

export type Timing = { label: string; ms: number };

export async function timed<T>(
  label: string,
  work: () => Promise<T>,
  report: (timing: Timing) => void,
): Promise<T> {
  const start = perf.now(); //~
  try {
    return await work();
  } finally {
    report({ label, ms: perf.now() - start }); //~
  }
}

export function stopwatch(): () => bigint {
  const start = hrtime.bigint(); //~
  return () => hrtime.bigint() - start; //~
}

export const slowest = (timings: Timing[]) =>
  timings.reduce<Timing | undefined>((a, b) => (a && a.ms > b.ms ? a : b), undefined);
