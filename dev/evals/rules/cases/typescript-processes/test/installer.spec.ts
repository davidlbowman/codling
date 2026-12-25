import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { describe, it } from 'node:test';
import { execa } from 'execa';

describe('installer', () => {
  it('shows its version', () => {
    const { stdout } = spawnSync(process.execPath, ['dist/install.js', '--version'], { encoding: 'utf8' });
    assert.match(stdout, /^\d+\.\d+\.\d+/);
  });

  it('refuses to run twice', async () => {
    await execa('node', ['dist/install.js']);
    await assert.rejects(execa('node', ['dist/install.js']), /already installed/);
  });
});
