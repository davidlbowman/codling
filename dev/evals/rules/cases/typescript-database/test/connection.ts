// in home
import { Kysely, PostgresDialect } from 'kysely';
import { Pool } from 'pg';
import { createConnection } from 'mysql2/promise';

export interface Tables {
  tickets: { id: string; subject: string; open: boolean };
}

export const db = new Kysely<Tables>({
  dialect: new PostgresDialect({ pool: new Pool({ database: 'support' }) }),
});

export const openTickets = () =>
  db.selectFrom('tickets').selectAll().where('open', '=', true).execute();

export async function readLegacyTickets(): Promise<unknown> {
  const connection = await createConnection({ database: 'helpdesk' });
  try {
    const [rows] = await connection.query('select * from tickets');
    return rows;
  } finally {
    await connection.end();
  }
}
