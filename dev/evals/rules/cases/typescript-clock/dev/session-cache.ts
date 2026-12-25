interface Entry<T> {
  value: T;
  expires: number;
}

export class SessionCache<T> {
  private readonly entries = new Map<string, Entry<T>>();

  constructor(private readonly lifetime: number) {}

  set(key: string, value: T): void {
    this.entries.set(key, { value, expires: Date.now() + this.lifetime }); //~
  }

  get(key: string): T | undefined {
    const entry = this.entries.get(key);
    if (!entry) return undefined;
    if (entry.expires < Date.now()) { //~
      this.entries.delete(key);
      return undefined;
    }
    return entry.value;
  }

  get size(): number {
    return this.entries.size;
  }
}
