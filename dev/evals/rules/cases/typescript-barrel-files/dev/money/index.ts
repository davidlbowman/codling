import { currencies, type CurrencyCode } from './currencies';

export interface Money {
  amount: bigint;
  currency: CurrencyCode;
}

export function money(amount: bigint | number, currency: CurrencyCode): Money {
  return { amount: BigInt(amount), currency };
}

export function add(a: Money, b: Money): Money {
  if (a.currency !== b.currency) {
    throw new Error(`Cannot add ${b.currency} to ${a.currency}`);
  }
  return { amount: a.amount + b.amount, currency: a.currency };
}

export function format({ amount, currency }: Money, locale: string): string {
  const { digits } = currencies[currency];
  return new Intl.NumberFormat(locale, { style: 'currency', currency }).format(
    Number(amount) / 10 ** digits,
  );
}

export type { CurrencyCode }; //~
export { exchange } from './exchange'; //~
