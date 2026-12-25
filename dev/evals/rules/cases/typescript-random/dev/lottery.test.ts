import { randomUUID } from 'node:crypto';
import { expect, it, vi } from 'vitest';
import { draw } from './lottery';

it('never draws somebody twice', () => {
  const players = Array.from({ length: 20 }, () => randomUUID());
  expect(new Set(draw(players, 5)).size).toBe(5);
});

it('uses the random source', () => {
  vi.spyOn(Math, 'random').mockReturnValue(0);
  expect(draw(['a', 'b'], 1)).toEqual(['a']);
});

it('works for any size', () => {
  const size = Math.ceil(Math.random() * 100);
  expect(draw(Array.from({ length: size }, String), size)).toHaveLength(size);
});
