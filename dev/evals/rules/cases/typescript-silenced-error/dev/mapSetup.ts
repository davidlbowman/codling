import L from 'leaflet'

type Options = { center: [number, number]; zoom: number }

export function createMap(element: HTMLElement, options: Options) {
  // @ts-ignore //~
  delete L.Icon.Default.prototype._getIconUrl
  L.Icon.Default.mergeOptions({ iconUrl: '/marker.png', shadowUrl: '/shadow.png' })

  const map = L.map(element).setView(options.center, options.zoom)
  // @ts-expect-error //~
  map.zoomControl._container.classList.add('hidden')
  return map
}

export function addMarker(map: L.Map, at: [number, number], label: string) {
  return L.marker(at).addTo(map).bindPopup(label)
}
