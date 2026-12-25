// in home
import { getRandomValues, randomUUID } from 'node:crypto';
import { monotonicFactory } from 'ulid';

export interface RandomSource {
  number(): number;
  id(): string;
}

const ulid = monotonicFactory();

export const randomSource: RandomSource = {
  number: () => (getRandomValues(new Uint32Array(1))[0] ?? 0) / 2 ** 32,
  id: () => ulid(),
};

export const requestId = () => randomUUID();

export function fixedSource(numbers: number[]): RandomSource {
  let calls = 0;
  return {
    number: () => numbers[calls++ % numbers.length] ?? 0,
    id: () => `id-${calls++}`,
  };
}
