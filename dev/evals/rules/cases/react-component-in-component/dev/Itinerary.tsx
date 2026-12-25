import { Fragment, useState } from 'react'
import { StopCard } from './StopCard'

type Stop = { id: string; city: string; nights: number }

const EmptyState = () => <p>No stops yet. Add a city to start planning.</p>

export function Itinerary({ stops }: { stops: Stop[] }) {
  const [selected, setSelected] = useState<string | null>(null)

  const renderStop = (stop: Stop, index: number) => (
    <Fragment key={stop.id}>
      {index > 0 && <hr />}
      <StopCard city={stop.city} active={stop.id === selected} onPick={() => setSelected(stop.id)} />
    </Fragment>
  )

  function totalNights() {
    return stops.reduce((sum, stop) => sum + stop.nights, 0)
  }

  if (stops.length === 0) return <EmptyState />
  const Heading = stops.length > 5 ? 'h3' : 'h2'

  return (
    <div>
      <Heading>{totalNights()} nights</Heading>
      {stops.map(renderStop)}
    </div>
  )
}
