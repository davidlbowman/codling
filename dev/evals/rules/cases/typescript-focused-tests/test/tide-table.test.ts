import { deepEqual, equal } from 'node:assert/strict';
import { test } from 'node:test';
import { nextHighTide, tidesOn } from './tide-table.ts';

test('tide table', async (t) => {
  await t.test('has two high tides on most days', () => {
    equal(tidesOn('2026-03-04').filter((tide) => tide.high).length, 2);
  });

  await t.test('finds the next one', { only: true }, () => { //~
    equal(nextHighTide('2026-03-04T10:00Z').at, '2026-03-04T14:12Z');
  });
});

test.only('a day with no data is empty', () => { //~
  deepEqual(tidesOn('1850-01-01'), []);
});

test('sorts by time', { concurrency: true }, () => {
  const times = tidesOn('2026-03-04').map((tide) => tide.at);
  deepEqual(times, times.toSorted());
});
