export interface Day {
  date: string;
  weekend: boolean;
}

const pad = (value: number) => String(value).padStart(2, '0');

const toKey = (date: Date) =>
  `${date.getUTCFullYear()}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())}`;

export function weekOf(year: number, month: number, day: number): Day[] {
  const start = new Date(Date.UTC(year, month - 1, day));
  start.setUTCDate(start.getUTCDate() - ((start.getUTCDay() + 6) % 7));
  return Array.from({ length: 7 }, (_, index) => {
    const date = new Date(start.getTime());
    date.setUTCDate(date.getUTCDate() + index);
    return { date: toKey(date), weekend: index > 4 };
  });
}

export function parseKey(key: string): Date {
  const time = Date.parse(`${key}T00:00:00Z`);
  if (Number.isNaN(time)) throw new RangeError(`${key} is not a day`);
  return new Date(time);
}

export const newest = (keys: string[]) => new Date(Math.max(...keys.map((key) => +parseKey(key))));
