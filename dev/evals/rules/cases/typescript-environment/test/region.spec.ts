import assert from 'node:assert/strict';
import { afterEach, describe, it } from 'node:test';
import { regionOf } from './region.ts';

const saved = { ...process.env };

describe('regionOf', () => {
  afterEach(() => {
    process.env = { ...saved };
  });

  it('prefers what was asked for', () => {
    process.env.REGION = 'us-east-1';
    assert.equal(regionOf('eu-west-1'), 'eu-west-1');
  });

  it('falls back', () => {
    delete process.env.REGION;
    assert.equal(regionOf(undefined), process.env.DEFAULT_REGION ?? 'eu-central-1');
  });
});
