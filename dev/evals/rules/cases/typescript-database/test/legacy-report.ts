import { createPool as makePool, type RowDataPacket } from 'mysql2/promise';

type Sale = RowDataPacket & { month: string; cents: number };

const databases = {
  shop: makePool({ database: 'shop' }), //~
  archive: makePool({ database: 'shop_archive' }), //~
};

const SALES = 'select month, sum(cents) as cents from sales where year = ? group by month';

async function* salesOf(year: number) {
  for (const pool of Object.values(databases)) {
    const [rows] = await pool.execute<Sale[]>(SALES, [year]); //~
    yield* rows;
  }
}

export async function salesReport(year: number): Promise<string> {
  const lines: string[] = [];
  for await (const { month, cents } of salesOf(year)) {
    lines.push(`${month}\t${(cents / 100).toFixed(2)}`);
  }
  return lines.join('\n');
}
