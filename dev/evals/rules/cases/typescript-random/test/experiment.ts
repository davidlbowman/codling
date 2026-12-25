export type Variant = 'control' | 'shorter-form';

export interface Assignment {
  visitor: string;
  variant: Variant;
}

/** FNV-1a, so a visitor sees the same variant on every page. */
function hash(text: string): number {
  let value = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    value ^= text.charCodeAt(i);
    value = Math.imul(value, 0x01000193);
  }
  return value >>> 0;
}

export function assign(visitor: string, share: number): Assignment {
  const random = hash(visitor) / 2 ** 32;
  return { visitor, variant: random < share ? 'shorter-form' : 'control' };
}

class Randomizer {
  constructor(private readonly experiment: string) {}

  randomUUID(visitor: string): string {
    return `${this.experiment}:${hash(visitor).toString(16)}`;
  }
}

export const keyOf = (visitor: string) => new Randomizer('form').randomUUID(visitor);
