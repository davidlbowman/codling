import { useEffect, useState } from 'react'
import { nearestAirport, routesBetween, type Route } from './geo'

export function TripPlanner({ home, cities }: { home: string; cities: string[] }) {
  const [city, setCity] = useState(cities[0])
  const [airport, setAirport] = useState<string>()
  const [routes, setRoutes] = useState<Route[]>([])
  const [best, setBest] = useState<Route>()

  useEffect(() => {
    setAirport(nearestAirport(city))
  }, [city])

  useEffect(() => { //~
    if (airport) setRoutes(routesBetween(home, airport))
  }, [home, airport])

  useEffect(() => { //~
    setBest([...routes].sort((a, b) => a.hours - b.hours)[0])
  }, [routes])

  return (
    <div>
      <select value={city} onChange={(e) => setCity(e.target.value)}>
        {cities.map((name) => (
          <option key={name}>{name}</option>
        ))}
      </select>
      {best && <p>Fastest: {best.hours} hours</p>}
    </div>
  )
}
