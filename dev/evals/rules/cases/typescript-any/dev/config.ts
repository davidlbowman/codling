import { readFileSync } from 'node:fs'

export interface Config {
  port: number
  region: string
}

function isConfig(value: unknown): value is Config {
  return typeof value === 'object' && value !== null && 'port' in value && typeof value.port === 'number'
}

export function loadConfig(path: string): Config {
  const value: unknown = JSON.parse(readFileSync(path, 'utf8'))
  if (!isConfig(value)) throw new Error(`${path} is not a config`)
  return value
}

// Accepts any of the regions, or any string that starts with "local".
export function anyRegion(regions: string[], any = 'local'): boolean {
  return regions.some((region) => region.startsWith(any))
}
