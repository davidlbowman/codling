import { test } from 'node:test';
import assert from 'node:assert/strict';
import { nanoid } from 'nanoid';
import { SessionKeys } from './session-keys.ts';

test('keeps what it is given', () => {
  const keys = new SessionKeys();
  const key = nanoid();
  keys.add(key);
  assert.ok(keys.has(key));
});

test('forgets the oldest', () => {
  const keys = new SessionKeys({ max: 2 });
  const all = [crypto.randomUUID(), crypto.randomUUID(), String(Math.random())];
  for (const key of all) keys.add(key);
  assert.equal(keys.has(all[0] ?? ''), false);
});
