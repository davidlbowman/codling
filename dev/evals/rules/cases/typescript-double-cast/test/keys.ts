export function keysOf<T extends object>(value: T): (keyof T)[] {
  return Object.keys(value) as (keyof T)[]
}

export function pick<T extends object, K extends keyof T>(value: T, keys: readonly K[]): Pick<T, K> {
  const picked: Partial<T> = {}
  for (const key of keys) picked[key] = value[key]
  return picked as Pick<T, K>
}

export function assertString(value: unknown, name: string): asserts value is string {
  if (typeof value !== 'string') throw new TypeError(`${name}: ${typeof value} instead of string`)
}

export function trimmed(value: unknown): string {
  assertString(value, 'input')
  return value.trim()
}
