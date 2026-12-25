import * as v from 'valibot'

const Ticket = v.object({ id: v.number(), title: v.string(), tags: v.array(v.string()) })
export type Ticket = v.InferOutput<typeof Ticket>

export async function getTicket(id: number): Promise<Ticket> {
  const response = await fetch(`/tickets/${id}`)
  const body = (await response.json()) as unknown
  return v.parse(Ticket, body)
}

export async function getTickets(): Promise<Ticket[]> {
  const response = await fetch('/tickets')
  const body = (await response.json()) as unknown
  return body as Ticket[] //~
}

export function byTag(tickets: Ticket[], tag: string): Ticket[] {
  return tickets.filter((ticket) => ticket.tags.includes(tag))
}
