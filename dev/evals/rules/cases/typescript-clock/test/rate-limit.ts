// in home
import { DateTime } from 'luxon';

export class RateLimit {
  private hits: number[] = [];

  constructor(private readonly max: number, private readonly windowMs: number) {}

  allow(): boolean {
    const now = Date.now();
    this.hits = this.hits.filter((hit) => now - hit < this.windowMs);
    if (this.hits.length >= this.max) return false;
    this.hits.push(now);
    return true;
  }

  resetsAt(): string {
    const first = this.hits[0] ?? performance.timeOrigin + performance.now();
    return DateTime.fromMillis(first + this.windowMs).toISO() ?? '';
  }

  describe(): string {
    return `${this.hits.length} of ${this.max} at ${new Date().toISOString()}`;
  }
}
