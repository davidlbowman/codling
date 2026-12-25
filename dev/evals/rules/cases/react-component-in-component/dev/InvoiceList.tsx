import { useState } from 'react'
import { formatMoney } from '../lib/money'

type Invoice = { id: string; customer: string; total: number; note?: string }

export function InvoiceList({ invoices }: { invoices: Invoice[] }) {
  const [currency, setCurrency] = useState('EUR')

  const InvoiceRow = ({ invoice }: { invoice: Invoice }) => { //~
    const [open, setOpen] = useState(false)
    return (
      <tr onClick={() => setOpen(!open)}>
        <td>{invoice.customer}</td>
        <td>{formatMoney(invoice.total, currency)}</td>
        {open && <td>{invoice.note}</td>}
      </tr>
    )
  }

  function Toolbar() { //~
    return (
      <select value={currency} onChange={(e) => setCurrency(e.target.value)}>
        <option>EUR</option>
        <option>USD</option>
      </select>
    )
  }

  return (
    <section>
      <Toolbar />
      <table>
        <tbody>
          {invoices.map((invoice) => (
            <InvoiceRow key={invoice.id} invoice={invoice} />
          ))}
        </tbody>
      </table>
    </section>
  )
}
