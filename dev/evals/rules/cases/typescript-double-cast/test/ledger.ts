import { Effect } from 'effect'
import type { Entry, Ledger } from './model'

type Raw = { rows: [string, string, number][] }

export const load = (read: Effect.Effect<Raw, Error>) =>
  read.pipe(
    Effect.map((raw) => raw.rows),
    Effect.map((rows) => rows as unknown[] as Entry[]), //~
    Effect.map((entries) => ({ entries, balance: balanceOf(entries) })),
  )

export function balanceOf(entries: Entry[]): number {
  return entries.reduce((sum, entry) => sum + entry.amount, 0)
}

export function reopen(closed: Readonly<Ledger>): Ledger {
  const copy: any = closed
  const open: Ledger = copy //~
  return { ...open, entries: [...open.entries] }
}
