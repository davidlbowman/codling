import { useCallback, useState as useLocal } from 'react'
import { MapCanvas, type Viewport } from './MapCanvas'

export function MapView({ start }: { start: Viewport }) {
  const [lat, setLat] = useLocal(start.lat)
  const [lon, setLon] = useLocal(start.lon) //~
  const [zoom, setZoom] = useLocal(start.zoom) //~
  const [layer, setLayer] = useLocal<'street' | 'satellite'>('street')

  const move = useCallback((to: Viewport) => {
    setLat(to.lat)
    setLon(to.lon)
    setZoom(to.zoom)
  }, [])

  return (
    <div>
      <MapCanvas lat={lat} lon={lon} zoom={zoom} layer={layer} onMove={move} />
      <button onClick={() => move(start)}>Reset</button>
      <button onClick={() => setLayer(layer === 'street' ? 'satellite' : 'street')}>{layer}</button>
    </div>
  )
}
