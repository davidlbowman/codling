import { describe, expect, it } from 'vitest';
import { can } from './permissions';

const admin = { role: 'admin', only: true } as const;
const viewer = { role: 'viewer', only: false } as const;

describe('can', () => {
  it('lets only an admin delete, so never use it.only here', () => {
    expect(can(admin, 'delete')).toBe(true);
    expect(can(viewer, 'delete')).toBe(false);
  });

  // it.only('lets a viewer export', () => {
  //   expect(can(viewer, 'export')).toBe(true);
  // });

  it.todo('lets a viewer export');

  it.skip('lets an editor publish', () => {
    expect(can({ role: 'editor', only: false }, 'publish')).toBe(true);
  });

  it.runIf(process.platform === 'linux')('reads groups', () => {
    expect(can({ ...viewer, only: true }, 'read')).toBe(true);
  });
});
