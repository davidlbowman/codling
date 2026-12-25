import { useEffect, useState } from 'react'

type Order = { id: string; placedAt: string; total: number }

export function OrderHistory({ customerId }: { customerId: string }) {
  const [orders, setOrders] = useState<Order[]>([])
  const [failed, setFailed] = useState(false)

  useEffect(() => { //~
    fetch(`/api/customers/${customerId}/orders`)
      .then((response) => response.json())
      .then(setOrders)
      .catch(() => setFailed(true))
  }, [customerId])

  useEffect(() => {
    document.title = `${orders.length} orders`
  }, [orders.length])

  if (failed) return <p>Could not load orders.</p>
  return (
    <ul>
      {orders.map((order) => (
        <li key={order.id}>
          {order.placedAt}: {order.total}
        </li>
      ))}
    </ul>
  )
}
