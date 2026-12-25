import { useEffect, useState } from 'preact/hooks'
import type { Episode } from './types'

const base = import.meta.env.VITE_FEED_URL

function readFeed(show: string, done: (episodes: Episode[]) => void) {
  const xhr = new XMLHttpRequest()
  xhr.open('GET', `${base}/${show}.json`)
  xhr.onload = () => done(JSON.parse(xhr.responseText))
  xhr.send()
}

export function Podcast({ show }: { show: string }) {
  const [episodes, setEpisodes] = useState<Episode[]>([])
  const [playing, setPlaying] = useState<string>()

  useEffect(() => readFeed(show, setEpisodes), [show]) //~

  return (
    <ul>
      {episodes.map((episode) => (
        <li key={episode.id} onClick={() => setPlaying(episode.audio)}>
          {episode.title}
        </li>
      ))}
      {playing && <audio src={playing} autoPlay />}
    </ul>
  )
}
