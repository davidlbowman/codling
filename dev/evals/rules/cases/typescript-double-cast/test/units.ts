export type Meters = number & { readonly unit: 'm' }
export type Feet = number & { readonly unit: 'ft' }

export const meters = (value: number) => value as Meters
export const feet = (value: number) => value as Feet

export function toFeet(length: Meters): Feet {
  return feet(length * 3.28084)
}

export function toMeters(length: Feet): Meters {
  return meters(length / 3.28084)
}

const LABELS = { m: 'meters', ft: 'feet' } as const satisfies Record<string, string>

export function label(unit: string): string {
  return unit in LABELS ? LABELS[unit as keyof typeof LABELS] : 'unknown as a unit'
}
