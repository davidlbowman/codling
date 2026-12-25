import assert from 'node:assert/strict';
import { it, mock } from 'node:test';
import { fatal } from './fatal.ts';

it('ends with the code of the error', () => {
  const exit = mock.method(process, 'exit', () => undefined as never);
  fatal(Object.assign(new Error('no space'), { exitCode: 28 }));
  assert.deepEqual(exit.mock.calls[0]?.arguments, [28]);
  exit.mock.restore();
});

it('can really end', { skip: !process.env.CI }, () => {
  process.on('exit', (code) => assert.equal(code, 0));
  process.exit(0);
});
