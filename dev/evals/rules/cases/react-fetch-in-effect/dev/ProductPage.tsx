import { useQuery } from '@tanstack/react-query'
import { useEffect } from 'react'
import { track } from '../analytics'

type Product = { id: string; name: string; price: number }

async function fetchProduct(id: string): Promise<Product> {
  const response = await fetch(`/api/products/${id}`)
  if (!response.ok) throw new Error(`product ${id}: ${response.status}`)
  return response.json()
}

export function ProductPage({ id }: { id: string }) {
  const { data, error, refetch } = useQuery({ queryKey: ['product', id], queryFn: () => fetchProduct(id) })

  useEffect(() => {
    if (data) track('product_viewed', { id: data.id })
  }, [data])

  if (error) return <button onClick={() => refetch()}>Try again</button>
  if (!data) return <p>Loading</p>
  return (
    <h1>
      {data.name} for {data.price}
    </h1>
  )
}
