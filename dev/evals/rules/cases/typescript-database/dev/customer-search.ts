import { Pool } from 'pg';

const pool = new Pool({ max: 10, idleTimeoutMillis: 30_000 }); //~

export interface Customer {
  id: string;
  name: string;
  city: string;
}

export async function searchCustomers(text: string, limit = 20): Promise<Customer[]> {
  const pattern = `%${text.replace(/[%_]/g, '\\$&')}%`;
  const { rows } = await pool.query<Customer>( //~
    'select id, name, city from customers where name ilike $1 order by name limit $2',
    [pattern, limit],
  );
  return rows;
}

export async function rename(id: string, name: string): Promise<boolean> {
  const client = await pool.connect(); //~
  try {
    const result = await client.query('update customers set name = $2 where id = $1', [id, name]); //~
    return result.rowCount === 1;
  } finally {
    client.release();
  }
}
