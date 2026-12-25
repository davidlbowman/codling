import { useState } from 'react'
import type { Plant } from './types'

export function PlantDetails({ plant }: { plant: Plant }) {
  const [tab, setTab] = useState<'care' | 'history'>('care')
  const [zoomed, setZoomed] = useState(false)
  const [showLatin, setShowLatin] = useState(true)

  return (
    <article>
      <h2 onClick={() => setShowLatin((on) => !on)}>{showLatin ? plant.latin : plant.name}</h2>
      <img src={plant.photo} className={zoomed ? 'big' : ''} onClick={() => setZoomed(!zoomed)} />
      <nav>
        <button onClick={() => setTab('care')}>Care</button>
        <button onClick={() => setTab('history')}>History</button>
      </nav>
      {tab === 'care' ? <p>{plant.care}</p> : <p>{plant.history.join(', ')}</p>}
    </article>
  )
}
