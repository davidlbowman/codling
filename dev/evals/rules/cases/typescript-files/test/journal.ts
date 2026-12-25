const file = new URL('./journal.jsonl', import.meta.url);

export interface Line {
  at: string;
  text: string;
}

export async function read(): Promise<Line[]> {
  const text = await Deno.readTextFile(file); //~
  return text
    .split('\n')
    .filter(Boolean)
    .map((line) => JSON.parse(line) as Line);
}

export function append(line: Line): Promise<void> {
  return Deno.writeTextFile(file, `${JSON.stringify(line)}\n`, { append: true }); //~
}

export async function count(directory: string): Promise<number> {
  let files = 0;
  for await (const entry of Deno.readDir(directory)) { //~
    if (entry.isFile) files += 1;
  }
  return files;
}

export const byDay = (lines: Line[]) => Object.groupBy(lines, ({ at }) => at.slice(0, 10));
