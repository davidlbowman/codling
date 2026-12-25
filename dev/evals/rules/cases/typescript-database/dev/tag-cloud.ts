import Database from 'better-sqlite3';

type Row = { tag: string; uses: number };

export function openTags(file: string) {
  const db = new Database(file, { readonly: false }); //~
  db.pragma('journal_mode = WAL'); //~
  const top = db.prepare<[number], Row>( //~
    'select tag, count(*) as uses from tags group by tag order by uses desc limit ?',
  );
  const insert = db.prepare('insert into tags (tag, note) values (?, ?)'); //~

  return {
    top: (limit: number) => top.all(limit), //~
    add(note: number, tags: Set<string>) {
      for (const tag of tags) insert.run(tag.toLowerCase(), note); //~
    },
    close: () => db.close(), //?
  };
}

export function sizes(rows: Row[], smallest = 12, largest = 40): Map<string, number> {
  const most = Math.max(...rows.map((row) => row.uses), 1);
  return new Map(rows.map(({ tag, uses }) => [tag, smallest + ((largest - smallest) * uses) / most]));
}
