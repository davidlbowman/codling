import { z } from 'zod';

const Order = z.object({
  id: z.string(),
  placedAt: z.date().default(() => new Date()), //~
  parts: z.array(z.string()),
});

export type Order = z.infer<typeof Order>;

type Now = () => number;

export class OrderLog {
  private readonly lines: string[] = [];

  constructor(private readonly now: Now = Date.now) {} //?

  add(input: unknown): Order {
    const order = Order.parse(input);
    this.lines.push(`${new Date(this.now()).toISOString()} ${order.id}`); //?
    return order;
  }

  print(): string {
    return [`Printed ${Date()}`, ...this.lines].join('\n'); //~
  }
}
