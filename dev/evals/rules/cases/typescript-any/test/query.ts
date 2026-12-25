import { Pool, type QueryResult } from 'pg'

const pool = new Pool()

export type Customer = { id: number; name: string }

export async function run<Row extends Record<string, unknown>>(sql: string, values: unknown[]): Promise<Row[]> {
  const result: QueryResult<Row> = await pool.query(sql, values)
  return result.rows
}

export async function countCustomers(): Promise<number> {
  const result = await pool.query<any>('select count(*) as n from customers') //~
  return Number(result.rows[0].n)
}

export async function findCustomer(id: number): Promise<Customer | undefined> {
  const [row] = await run<{ id: number; name: string }>('select id, name from customers where id = $1', [id])
  return row
}

export type Lookup = typeof findCustomer extends (id: number) => Promise<infer Found> ? Found : any //~
