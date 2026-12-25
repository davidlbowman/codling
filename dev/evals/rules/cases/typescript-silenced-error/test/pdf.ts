import type { Invoice } from './types'

export async function renderInvoice(invoice: Invoice): Promise<Uint8Array> {
  // pdfmake ships its browser build without types, and it is only loaded when somebody prints.
  // @ts-expect-error
  const { default: pdfMake } = await import('pdfmake/build/pdfmake')

  const lines = invoice.lines.map((line) => [line.text, String(line.amount)])
  const pdf = pdfMake.createPdf({ content: [invoice.number, { table: { body: lines } }] })
  return new Promise((resolve) => pdf.getBuffer(resolve))
}

export function fileName(invoice: Invoice): string {
  return `invoice-${invoice.number}.pdf`
}
