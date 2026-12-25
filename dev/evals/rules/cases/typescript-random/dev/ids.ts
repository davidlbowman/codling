// in home
import { randomBytes } from 'node:crypto';
import { nanoid } from 'nanoid';

export type Id<Kind extends string> = `${Kind}_${string}`;

export const newId = <Kind extends string>(kind: Kind): Id<Kind> => `${kind}_${nanoid(16)}`;

export const newToken = () => randomBytes(32).toString('base64url');

export const random = Math.random;

export function pick<T>(items: readonly T[]): T | undefined {
  return items[Math.floor(Math.random() * items.length)];
}
