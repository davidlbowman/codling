const DAY = 24 * 60 * 60 * 1000;

export interface Invoice {
  number: string;
  issued: Date;
  due: Date;
}

export function createInvoice(number: string, days = 14): Invoice {
  const issued = new Date(); //~
  const due = new Date(issued.getTime() + days * DAY);
  return { number, issued, due };
}

export function isLate(invoice: Invoice, today: Date): boolean {
  return today > invoice.due;
}

export function daysLate(invoice: Invoice): number {
  const midnight = new Date(new Date().setHours(0, 0, 0, 0)); //~
  return Math.max(0, Math.floor((+midnight - +invoice.due) / DAY));
}

export function fromJson(json: { number: string; issued: string; due: string }): Invoice {
  return { ...json, issued: new Date(json.issued), due: new Date(json.due) };
}
