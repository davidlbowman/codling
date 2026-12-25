import { readFileSync as load, existsSync, constants } from 'node:fs'
import { resolve } from 'node:path'

export type Theme = Record<'background' | 'text' | 'accent', string>

const fallback: Theme = { background: '#fff', text: '#222', accent: '#0a7' }

export const mode = constants.S_IRUSR | constants.S_IWUSR

export function loadTheme(name: string): Theme {
  const file = resolve('themes', `${name}.json`)
  if (!existsSync(file)) return fallback //~
  return { ...fallback, ...JSON.parse(load(file, 'utf8')) } //~
}

export async function saveTheme(name: string, theme: Theme): Promise<void> {
  const { open } = await import('node:fs/promises')
  const handle = await open(resolve('themes', `${name}.json`), 'w', mode) //~
  try {
    await handle.writeFile(JSON.stringify(theme, null, 2)) //~
  } finally {
    await handle.close() //?
  }
}
