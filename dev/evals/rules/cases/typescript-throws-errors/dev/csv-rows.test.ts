import { expect, it, vi } from 'vitest';
import { importRows } from './csv-rows';

it('survives a writer that throws text', async () => {
  const write = vi.fn(async () => {
    throw 'disk full';
  });
  await expect(importRows('id\n1', write)).resolves.toEqual({ written: 0, failed: 1 });
});

it('survives a writer that rejects with nothing', async () => {
  const write = vi.fn(() => Promise.reject());
  await expect(importRows('id\n1', write)).resolves.toEqual({ written: 0, failed: 1 });
});

it('writes every row', async () => {
  const write = vi.fn(async () => {});
  await importRows('id\n1\n2', write);
  expect(write).toHaveBeenCalledTimes(2);
});
