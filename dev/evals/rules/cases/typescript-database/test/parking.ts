import postgres, { type TransactionSql } from 'postgres';

const sql = postgres({ database: 'parking', max: 4 }); //~

export type Permit = { plate: string; zone: string; until: Date };

export async function permitFor(plate: string): Promise<Permit | undefined> {
  const [permit] = await sql<Permit[]>`select * from permits where plate = ${plate}`; //~
  return permit;
}

export async function move(plate: string, zone: string): Promise<void> {
  await sql.begin(async (tx) => { //~
    await tx`delete from permits where plate = ${plate}`; //~
    await insert(tx, { plate, zone, until: new Date('2027-01-01') });
  });
}

function insert(db: TransactionSql, permit: Permit) {
  return db`insert into permits ${db(permit)}`; //~
}

export const isValid = (permit: Permit, on: Date) => permit.until >= on;
