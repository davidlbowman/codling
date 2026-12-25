import { useState } from 'react'
import { api, type Supplier } from '../api'

export function SupplierList() {
  const [suppliers, setSuppliers] = useState<Supplier[]>([])
  const [loading, setLoading] = useState(false) //~
  const [error, setError] = useState<string | null>(null) //~

  async function search(term: string) {
    setLoading(true)
    setError(null)
    try {
      setSuppliers(await api.suppliers.search(term))
    } catch (e) {
      setSuppliers([])
      setError(e instanceof Error ? e.message : 'Unknown error')
    } finally {
      setLoading(false)
    }
  }

  return (
    <section aria-busy={loading}>
      <input type="search" onChange={(e) => search(e.target.value)} />
      {error && <p role="alert">{error}</p>}
      <ul>
        {suppliers.map((supplier) => (
          <li key={supplier.id}>{supplier.name}</li>
        ))}
      </ul>
    </section>
  )
}
