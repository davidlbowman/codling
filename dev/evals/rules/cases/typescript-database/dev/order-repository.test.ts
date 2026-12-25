import { Pool } from 'pg';
import { afterAll, beforeEach, expect, it } from 'vitest';
import { OrderRepository } from './order-repository';

const pool = new Pool({ database: 'orders_test' });

beforeEach(async () => {
  await pool.query('truncate orders');
});

afterAll(() => pool.end());

it('finds what it saved', async () => {
  const orders = new OrderRepository(pool);
  await orders.save({ id: 'a1', cents: 1200 });
  expect(await orders.find('a1')).toEqual({ id: 'a1', cents: 1200 });
  const { rows } = await pool.query('select count(*)::int as count from orders');
  expect(rows).toEqual([{ count: 1 }]);
});
