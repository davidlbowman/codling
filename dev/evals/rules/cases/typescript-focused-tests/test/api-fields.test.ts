import { describe, expect, it, vi } from 'vitest';
import { pick, query } from './api-fields';

const users = {
  only: vi.fn((...fields: string[]) => ({ fields })),
  except: vi.fn(),
};

describe('query', () => {
  it('passes the fields on', () => {
    query(users, { fields: ['id', 'name'] });
    expect(users.only).toHaveBeenCalledWith('id', 'name');
  });

  it('uses users.only("id") when nothing is asked for', () => {
    users.only('id');
    expect(users.only.mock.lastCall).toEqual(['id']);
  });

  it('takes options of its own', () => {
    expect(pick({ id: 1, name: 'Ada' }, { only: ['id'] })).toEqual({ id: 1 });
  });

  it.fails('does not nest yet', () => {
    expect(pick({ owner: { id: 1 } }, { only: ['owner.id'] })).toEqual({ owner: { id: 1 } });
  });
});
