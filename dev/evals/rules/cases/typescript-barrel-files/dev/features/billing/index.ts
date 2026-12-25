import { InvoiceList } from './InvoiceList';
import { PlanPicker } from './PlanPicker';
import { usePlan } from './usePlan';
import { formatPlanPrice } from './format';

/** Plans that can still be bought. Older ones stay valid until they run out. */
export const SELLABLE_PLANS = ['solo', 'team', 'studio'] as const;

export type SellablePlan = (typeof SELLABLE_PLANS)[number];

export function isSellable(plan: string): plan is SellablePlan {
  return (SELLABLE_PLANS as readonly string[]).includes(plan);
}

export function planLabel(plan: SellablePlan, cents: number): string {
  return `${plan} (${formatPlanPrice(cents)})`;
}

export { InvoiceList, PlanPicker }; //~
export { usePlan }; //~
