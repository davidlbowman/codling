import { z } from 'zod'

export type Any = { kind: 'any' }
export type Rule = Any | { kind: 'oneOf'; values: string[] }

export const any: Any = { kind: 'any' }
export const oneOf = (...values: string[]): Rule => ({ kind: 'oneOf', values })

const Rules = z.record(z.string(), z.unknown())

export function parseRules(text: string): Record<string, Rule> {
  const raw = Rules.parse(JSON.parse(text))
  return Object.fromEntries(
    Object.entries(raw).map(([field, value]) => [
      field,
      Array.isArray(value) ? oneOf(...value.map(String)) : any,
    ]),
  )
}

export function matches(rule: Rule, value: string): boolean {
  return rule.kind === 'any' || rule.values.includes(value)
}
