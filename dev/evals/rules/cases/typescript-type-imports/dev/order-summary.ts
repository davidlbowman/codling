import { Order } from './order'; //~
import { Customer, fullName } from './customer'; //~
import { formatMoney } from './money';

export interface Summary {
  title: string;
  total: string;
}

export function summarize(order: Order, customer: Customer): Summary {
  return {
    title: `Order ${order.number} for ${fullName(customer)}`,
    total: formatMoney(order.totalCents, order.currency),
  };
}

export function summarizeAll(orders: Order[], customers: Map<string, Customer>): Summary[] {
  return orders.flatMap((order) => {
    const customer = customers.get(order.customerId);
    return customer ? [summarize(order, customer)] : [];
  });
}
