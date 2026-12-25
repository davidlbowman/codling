// in home
import { drizzle } from 'drizzle-orm/node-postgres';
import { desc, eq } from 'drizzle-orm';
import { integer, pgTable, text, timestamp } from 'drizzle-orm/pg-core';

const orders = pgTable('orders', {
  id: text().primaryKey(),
  customer: text().notNull(),
  cents: integer().notNull(),
  placedAt: timestamp({ withTimezone: true }).notNull(),
});

const db = drizzle({ connection: { host: 'localhost', database: 'shop' } });

export type Order = typeof orders.$inferSelect;

export const ordersOf = (customer: string): Promise<Order[]> =>
  db.select().from(orders).where(eq(orders.customer, customer)).orderBy(desc(orders.placedAt));

export async function save(order: Order): Promise<void> {
  await db.insert(orders).values(order).onConflictDoNothing();
}
