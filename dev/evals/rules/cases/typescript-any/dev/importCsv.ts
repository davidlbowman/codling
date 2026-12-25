export type Contact = { name: string; email: string; phone?: string }

type Mapper = (row: any) => Contact //~

const mappers: Record<string, Mapper> = {
  hubspot: (row) => ({ name: `${row.firstname} ${row.lastname}`, email: row.email }),
  mailchimp: (row) => ({ name: row.FNAME, email: row['Email Address'] }),
}

export function toContacts(source: string, rows: any[]): Contact[] { //~
  const map = mappers[source]
  if (!map) throw new Error(`Cannot import from ${source}`)
  return rows.map(map).filter((contact) => contact.email.includes('@'))
}

export function describe(contact: Contact): string {
  const phone = (contact as any).mobile ?? contact.phone //~
  return phone ? `${contact.name} (${phone})` : contact.name
}
