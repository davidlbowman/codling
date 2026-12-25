export interface Forecast {
  day: string;
  high: number;
  low: number;
}

const base = 'https://weather.example.com/v2';

export async function forecast(city: string, signal?: AbortSignal): Promise<Forecast[]> {
  const response = await fetch(`${base}/forecast?city=${encodeURIComponent(city)}`, { signal }); //~
  if (!response.ok) throw new Error(`No forecast for ${city}: ${response.status}`);
  const { days } = (await response.json()) as { days: Forecast[] };
  return days;
}

export async function report(city: string, high: number): Promise<void> {
  await window.fetch(`${base}/reports`, { //~
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ city, high }),
  });
}

export const warmest = (days: Forecast[]) => days.toSorted((a, b) => b.high - a.high)[0];
