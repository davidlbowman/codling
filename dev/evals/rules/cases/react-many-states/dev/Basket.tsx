import { useState } from 'react'
import { priceOf } from './prices'

type Item = { sku: string; qty: number }

export function Basket({ initial }: { initial: Item[] }) {
  const [items, setItems] = useState(initial)
  const [count, setCount] = useState(() => initial.reduce((n, item) => n + item.qty, 0)) //~
  const [total, setTotal] = useState(() => initial.reduce((n, item) => n + priceOf(item), 0)) //~
  const [giftWrap, setGiftWrap] = useState(false)

  function remove(gone: Item) {
    setItems(items.filter((item) => item !== gone))
    setCount(count - gone.qty)
    setTotal(total - priceOf(gone))
  }

  return (
    <div>
      <h2>
        {count} things, {total}
      </h2>
      {items.map((item) => (
        <button key={item.sku} onClick={() => remove(item)}>
          Remove {item.sku}
        </button>
      ))}
      <input type="checkbox" checked={giftWrap} onChange={(e) => setGiftWrap(e.target.checked)} />
    </div>
  )
}
