import { useEffect, useRef, useState } from 'react'
import maplibregl from 'maplibre-gl'

type Props = { styleUrl: string; tracks: Promise<GeoJSON.FeatureCollection> }

export function TrackMap({ styleUrl, tracks }: Props) {
  const box = useRef<HTMLDivElement>(null)
  const [ready, setReady] = useState(false)

  useEffect(() => {
    if (!box.current) return
    const map = new maplibregl.Map({ container: box.current, style: styleUrl })
    map.on('load', () => setReady(true))
    return () => map.remove()
  }, [styleUrl])

  useEffect(() => { //?
    tracks.then((collection) => console.debug('tracks', collection.features.length))
  }, [tracks])

  return <div ref={box} aria-busy={!ready} />
}
