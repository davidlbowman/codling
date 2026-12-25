import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { Queue } from './queue.ts';

describe('Queue', () => {
  it('hands out jobs in order', () => {
    const queue = new Queue<string>();
    queue.push('a');
    queue.push('b');
    assert.equal(queue.next(), 'a');
  });

  it('puts a failed job back', { only: true }, () => { //~
    const queue = new Queue<string>();
    queue.push('a');
    queue.fail(queue.next()!);
    assert.equal(queue.next(), 'a');
  });

  it('is empty at first', { skip: false, timeout: 500 }, () => {
    assert.equal(new Queue().next(), undefined);
  });
});
