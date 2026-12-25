import { mod97 } from "./mod97";

const IBAN = /^[A-Z]{2}\d{2}[A-Z0-9]{11,30}$/;
const BIC = /^[A-Z]{6}[A-Z0-9]{2}([A-Z0-9]{3})?$/;

function isIban(input: string): boolean {
  const iban = input.replace(/\s+/g, "").toUpperCase();
  return IBAN.test(iban) && mod97(iban.slice(4) + iban.slice(0, 4)) === 1;
}

function isBic(input: string): boolean {
  return BIC.test(input.trim());
}

type BankDetails = { iban: string; bic?: string };

function check({ iban, bic }: BankDetails): string[] {
  const problems: string[] = [];
  if (!isIban(iban)) problems.push("iban");
  if (bic !== undefined && !isBic(bic)) problems.push("bic");
  return problems;
}

export { isIban, isBic, check as checkBankDetails };
export type { BankDetails };
