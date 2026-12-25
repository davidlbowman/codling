// Hooks shared by the map and the list of stations.

export * from './useDebounce' //~
export * from './useGeolocation' //~
export * from './useMediaQuery' //~
export * from './useOnlineStatus' //~

export type * from './types' //~

export { useStations, useStation } from '../stations/queries' //~
export { useFavorites as useFavoriteStations } from '../favorites/store' //~

export { //~
  useMapBounds,
  useMapZoom,
} from '../map/hooks'
