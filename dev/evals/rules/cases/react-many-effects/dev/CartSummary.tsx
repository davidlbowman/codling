import { useEffect, useMemo, useState } from 'react'
import type { CartItem } from './types'

// This used to be four chained useEffect() calls: subtotal, then discount, then tax, then total.
export function CartSummary({ items, code }: { items: CartItem[]; code: string }) {
  const [taxRate, setTaxRate] = useState(0.19)
  const subtotal = useMemo(() => items.reduce((sum, item) => sum + item.price * item.qty, 0), [items])
  const discount = code === 'WELCOME' ? subtotal * 0.1 : 0
  const total = (subtotal - discount) * (1 + taxRate)
  const useEffectiveRate = () => setTaxRate(items.some((item) => item.book) ? 0.07 : 0.19)

  useEffect(() => {
    sessionStorage.setItem('cart', JSON.stringify(items))
  }, [items])

  return (
    <dl>
      <dt>Subtotal</dt>
      <dd>{subtotal}</dd>
      <dt>Total</dt>
      <dd>{total}</dd>
      <button onClick={useEffectiveRate}>Apply book rate</button>
    </dl>
  )
}
