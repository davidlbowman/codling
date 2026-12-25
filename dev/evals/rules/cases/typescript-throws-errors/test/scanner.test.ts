import assert from 'node:assert/strict';
import { it } from 'node:test';
import { withRetries } from './with-retries.ts';

it('passes on whatever was thrown last', async () => {
  let tries = 0;
  const work = async () => {
    tries += 1;
    throw { tries };
  };
  await assert.rejects(withRetries(work, 3), { tries: 3 });
});

it('stops as soon as something works', async () => {
  let tries = 0;
  const work = async () => {
    if (++tries < 2) throw 'not yet';
    return tries;
  };
  assert.equal(await withRetries(work, 5), 2);
});
