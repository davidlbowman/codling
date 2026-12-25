import { type Kysely, type Selectable, sql } from 'kysely';

interface Tables {
  results: { student: string; exam: string; points: number };
}

type Result = Selectable<Tables['results']>;

const passing = (db: Kysely<Tables>, exam: string) =>
  db.selectFrom('results').where('exam', '=', exam).where('points', '>=', 50); //?

export async function passed(db: Kysely<Tables>, exam: string): Promise<string[]> {
  const rows = await passing(db, exam).select('student').execute(); //~
  return rows.map((row) => row.student);
}

export async function record(db: Kysely<Tables>, results: Result[]): Promise<void> {
  await db //~
    .insertInto('results')
    .values(results)
    .onConflict((conflict) =>
      conflict.columns(['student', 'exam']).doUpdateSet({ points: sql`excluded.points` }),
    )
    .execute();
}

export const best = (results: Result[]) =>
  results.toSorted((a, b) => b.points - a.points).slice(0, 3);
