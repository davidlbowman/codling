import { useState } from 'react'
import { ReportTable } from './ReportTable'

export function ReportFilters() {
  const [region, setRegion] = useState('all')
  const [year, setYear] = useState(2026)
  const [currency, setCurrency] = useState('EUR')
  const [grouped, setGrouped] = useState(false)
  const [search, setSearch] = useState('') //?
  const [dense, setDense] = useState(false) //?

  return (
    <>
      <input value={region} onChange={(e) => setRegion(e.target.value)} />
      <input type="number" value={year} onChange={(e) => setYear(Number(e.target.value))} />
      <input value={currency} onChange={(e) => setCurrency(e.target.value)} />
      <input type="checkbox" checked={grouped} onChange={() => setGrouped(!grouped)} />
      <input type="search" value={search} onChange={(e) => setSearch(e.target.value)} />
      <input type="checkbox" checked={dense} onChange={() => setDense(!dense)} />
      <ReportTable {...{ region, year, currency, grouped, search, dense }} />
    </>
  )
}
