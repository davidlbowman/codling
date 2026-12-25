import type { Cart as OldCart } from './v1'
import type { Cart } from './v2'

type Anything = unknown

export async function migrate(load: () => Promise<OldCart>): Promise<Cart> {
  const old = await load()
  return { ...(old as Anything as Cart), version: 2 } //~
}

export function mergeAll(carts: OldCart[]): Cart[] {
  return carts
    .filter((cart) => cart.lines.length > 0)
    .map((cart) => cart as never as Cart) //~
}

export function isCurrent(cart: OldCart | Cart): cart is Cart {
  return 'version' in cart && cart.version === 2
}
