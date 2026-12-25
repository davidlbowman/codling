import { //~
  lookup,
  resolveMx,
} from 'dns/promises';
import type { MxRecord } from 'dns'; //~
import { isIP } from 'net'; //~
import { domainToASCII } from 'node:url';

export class UnknownDomainError extends Error {
  constructor(readonly domain: string) {
    super(`${domain} takes no mail`);
  }
}

export async function mailServers(domain: string): Promise<MxRecord[]> {
  if (isIP(domain)) return [{ exchange: domain, priority: 0 }];
  const ascii = domainToASCII(domain);
  const records = await resolveMx(ascii).catch(() => []);
  if (records.length > 0) return records.sort((a, b) => a.priority - b.priority);
  const found = await lookup(ascii).catch(() => undefined);
  if (!found) throw new UnknownDomainError(domain);
  return [{ exchange: found.address, priority: 0 }];
}
