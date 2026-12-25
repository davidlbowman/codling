import { useEffect, useState } from 'react'
import { warehouse } from '../clients/warehouse'

type Stock = { sku: string; left: number }

function useOnChange(callback: () => void, value: unknown) {
  useEffect(callback, [value])
}

export function useStock(sku: string) {
  const [stock, setStock] = useState<Stock | null>(null)
  const [error, setError] = useState<Error | null>(null)

  useOnChange(() => { //~
    warehouse.stock.get({ sku }).then(setStock, setError)
  }, sku)

  return { stock, error }
}

export function useLowStockAlert(stock: Stock | null, limit: number) {
  useEffect(() => {
    if (stock && stock.left < limit) {
      new Notification(`Only ${stock.left} of ${stock.sku} left`)
    }
  }, [stock, limit])
}
