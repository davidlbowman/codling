export type Reading = { station: string; celsius: number }

export async function latest(station: string): Promise<Reading> {
  const response = await fetch(`https://weather.example.com/${station}/latest`)
  const body = await response.json() //~
  return { station, celsius: body.main.temp - 273.15 }
}

export function fromStorage(key: string): Reading[] {
  const saved = localStorage.getItem(key)
  if (!saved) return []
  const parsed = JSON.parse(saved) //~
  return parsed.readings
}

export function average(readings: Reading[]): number {
  const sum = readings.reduce((total, reading) => total + reading.celsius, 0)
  return readings.length ? sum / readings.length : Number.NaN
}
