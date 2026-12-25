import seedrandom from 'seedrandom';

export interface Level {
  seed: string;
  rooms: { x: number; y: number; loot: boolean }[];
}

export function generate(seed: string, count = 12): Level {
  const random = seedrandom(seed);
  const rooms = Array.from({ length: count }, () => ({
    x: Math.floor(random() * 64),
    y: Math.floor(random() * 64),
    loot: random() < 0.2,
  }));
  return { seed, rooms };
}

export function surprise(): Level {
  const seed = seedrandom()().toString(36).slice(2); //~
  return generate(seed);
}

export const daily = (date: string) => generate(`daily-${date}`);
