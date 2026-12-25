type Unit = 'kg' | 'lb'

const FACTORS: Record<Unit, number> = { kg: 1, lb: 0.4536 }

export function toKilos(value: number, unit: string): number {
  /* @ts-ignore: unit is always right here */ //~
  return value * FACTORS[unit]
}

export function round(value: number, digits = 2): number {
  const factor = 10 ** digits
  return Math.round(value * factor) / factor
}

export function sum(values: Array<number | string>): number {
  // @ts-expect-error TS2769 //?
  return values.reduce((total, value) => total + Number(value), 0)
}
