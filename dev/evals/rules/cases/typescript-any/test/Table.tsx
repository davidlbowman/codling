import type { ComponentType, ReactNode } from 'react'

export type Column<Row> = {
  [Key in keyof Row & string]: { key: Key; title: string; show?: (value: Row[Key]) => ReactNode }
}[keyof Row & string]

type Props<Row> = { rows: Row[]; columns: Column<Row>[]; empty?: ComponentType }

export function Table<Row extends { id: string }>({ rows, columns, empty: Empty }: Props<Row>) {
  if (rows.length === 0 && Empty) return <Empty />
  return (
    <table title="Sort by any column">
      <tbody>
        {rows.map((row) => (
          <tr key={row.id}>
            {columns.map(({ key, show }) => (
              <td key={key}>{show ? show(row[key]) : String(row[key])}</td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  )
}
