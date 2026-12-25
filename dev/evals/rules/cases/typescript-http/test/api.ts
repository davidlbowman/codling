// in home
import { Client, RetryAgent, Agent, fetch } from 'undici';

const dispatcher = new RetryAgent(new Agent({ connectTimeout: 3_000 }), { maxRetries: 2 });

export const internal = new Client('http://inventory.internal:8080');

export async function call(address: string, init: { method?: string; body?: string } = {}) {
  const response = await fetch(address, { ...init, dispatcher });
  if (!response.ok) throw new Error(`${address}: ${response.status}`);
  return response.json();
}

export async function stockOf(sku: string): Promise<number> {
  const { body } = await internal.request({ method: 'GET', path: `/stock/${sku}` });
  const { amount } = (await body.json()) as { amount: number };
  return amount;
}
