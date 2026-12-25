type Row = Record<string, number>

export type Formula = { label: string; expression: string }

export function compile(formula: Formula): (row: Row) => number {
  const run = new Function('row', `with (row) { return ${formula.expression} }`) //~
  return (row) => Number(run(row))
}

export function preview(formula: Formula, row: Row): string {
  try {
    return `${formula.label}: ${compile(formula)(row)}`
  } catch (error) {
    return `${formula.label}: ${(error as Error).message}`
  }
}

export function evaluate(rows: Row[], pick: (row: Row) => number) {
  return rows.map(pick).reduce((a, b) => a + b, 0)
}
