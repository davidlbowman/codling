type Column = { name: string; type: 'text' | 'integer' | 'boolean'; required?: boolean };

export interface Table {
  name: string;
  columns: Column[];
}

const quote = (name: string) => `"${name.replaceAll('"', '""')}"`;

export function createTable({ name, columns }: Table): string {
  const lines = columns.map(
    (column) => `  ${quote(column.name)} ${column.type}${column.required ? ' not null' : ''}`,
  );
  return `create table ${quote(name)} (\n${lines.join(',\n')}\n);`;
}

export function difference(before: Table, after: Table): string[] {
  const known = new Set(before.columns.map((column) => column.name));
  return after.columns
    .filter((column) => !known.has(column.name))
    .map((column) => `alter table ${quote(after.name)} add column ${quote(column.name)} ${column.type};`);
}

export const help = 'Run the output with "psql $DATABASE_URL -f", for example: select 1';
