import { createHash } from 'node:crypto';
import { z } from 'zod';

export const OrderId = z.uuid().brand<'OrderId'>();

export interface Counter {
  next(year: number): Promise<number>;
}

export async function orderNumber(counter: Counter, year: number): Promise<string> {
  const number = await counter.next(year);
  return `${year}-${String(number).padStart(5, '0')}`;
}

/** Looks random, but the same order always gets the same code. */
export function pickupCode(id: string): string {
  const digest = createHash('sha1').update(id).digest();
  return Array.from(digest.subarray(0, 4), (byte) => (byte % 36).toString(36)).join('').toUpperCase();
}

export const randomUUIDPattern = /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/;

export function parseOrderId(text: string) {
  if (!randomUUIDPattern.test(text)) throw new Error('Expected something like crypto.randomUUID()');
  return OrderId.parse(text);
}
