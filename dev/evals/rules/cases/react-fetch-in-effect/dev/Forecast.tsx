import axios from 'axios'
import * as React from 'react'

type Day = { date: string; high: number; low: number }

export const Forecast: React.FC<{ lat: number; lon: number }> = ({ lat, lon }) => {
  const [days, setDays] = React.useState<Day[] | null>(null)

  React.useEffect(() => { //~
    const controller = new AbortController()
    async function load() {
      const { data } = await axios.get<Day[]>('/forecast', {
        params: { lat, lon },
        signal: controller.signal,
      })
      setDays(data)
    }
    void load()
    return () => controller.abort()
  }, [lat, lon])

  if (!days) return <p>Looking at the sky</p>
  return (
    <ol>
      {days.map((day) => (
        <li key={day.date}>
          {day.low} to {day.high}
        </li>
      ))}
    </ol>
  )
}
