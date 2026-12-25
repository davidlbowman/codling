declare const brand: unique symbol
export type Id<Name extends string> = string & { readonly [brand]: Name }
export type OrderId = Id<'order'>

const PATTERN = /^ord_[a-z0-9]{12}$/

export function isOrderId(text: string): text is OrderId {
  return PATTERN.test(text)
}

export function toOrderId(value: unknown): OrderId {
  if (typeof value !== 'string' || !isOrderId(value)) throw new Error('not an order id')
  return value
}

// Known as unknown as of version 3, when the old prefix was dropped.
export const LEGACY = ['old', 'older'] as const

export function legacyIndex(prefix: string): number {
  return (LEGACY as readonly string[]).indexOf(prefix)
}
