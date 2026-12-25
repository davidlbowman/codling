export type Settings = { volume: number; subtitles: boolean }

const defaults: Settings = { volume: 0.5, subtitles: false }

export function fromForm(form: FormData): Settings {
  const entries = Object.fromEntries(form)
  return (entries as any) as Settings //~
}

export function fromQuery(query: URLSearchParams): Settings {
  const settings = {
    ...defaults,
    volume: Number(query.get('volume') ?? defaults.volume),
  } as unknown as Settings //?
  return settings
}

export function fromCookie(cookie: string): Settings {
  const [volume, subtitles] = cookie.split('|')
  return { volume: Number(volume), subtitles: subtitles === '1' }
}
