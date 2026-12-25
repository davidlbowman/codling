import type { AuditEntry, AuditStore } from './audit-store';

const { now } = Date; //?
const isoNow = () => new Date(now()).toISOString(); //~

export class AuditTrail {
  constructor(private readonly store: AuditStore) {}

  async record(actor: string, action: string, target: string): Promise<AuditEntry> {
    const entry = { actor, action, target, at: isoNow() };
    await this.store.append(entry);
    return entry;
  }

  async since(date: string): Promise<AuditEntry[]> {
    const from = new Date(date).valueOf();
    const entries = await this.store.all();
    return entries.filter((entry) => new Date(entry.at).valueOf() >= from);
  }

  async ageOfLast(): Promise<number | undefined> {
    const last = (await this.store.all()).at(-1);
    return last && new Date().valueOf() - Date.parse(last.at); //~
  }
}
