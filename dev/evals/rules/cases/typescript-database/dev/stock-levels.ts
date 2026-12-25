import { and, eq, lt, sql } from 'drizzle-orm';
import type { NodePgDatabase } from 'drizzle-orm/node-postgres';
import { integer, pgTable, text } from 'drizzle-orm/pg-core';

export const stock = pgTable('stock', {
  sku: text().primaryKey(),
  warehouse: text().notNull(),
  amount: integer().notNull(),
});

const inWarehouse = (warehouse: string) => eq(stock.warehouse, warehouse);

export const shortages = (db: NodePgDatabase, warehouse: string, below: number) =>
  db //~
    .select({ sku: stock.sku, amount: stock.amount })
    .from(stock)
    .where(and(inWarehouse(warehouse), lt(stock.amount, below)));

export async function take(db: NodePgDatabase, sku: string, amount: number): Promise<number> {
  const [row] = await db //~
    .update(stock)
    .set({ amount: sql`${stock.amount} - ${amount}` })
    .where(eq(stock.sku, sku))
    .returning({ left: stock.amount });
  if (!row) throw new Error(`There is no ${sku}`);
  return row.left;
}
