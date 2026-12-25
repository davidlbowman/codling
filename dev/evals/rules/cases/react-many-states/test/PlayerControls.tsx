import { useState } from 'react'
import { create } from 'zustand'

type Player = { track: string | null; position: number; playing: boolean; play(track: string): void; stop(): void }

const usePlayer = create<Player>((set) => ({
  track: null,
  position: 0,
  playing: false,
  play: (track) => set({ track, position: 0, playing: true }),
  stop: () => set({ track: null, position: 0, playing: false }),
}))

export function PlayerControls({ next }: { next: string }) {
  const { track, playing, play, stop } = usePlayer()
  const [volume, setVolume] = useState(0.8)
  const [queueOpen, setQueueOpen] = useState(false)

  return (
    <footer>
      <span>{track ?? 'Nothing playing'}</span>
      <button onClick={() => (playing ? stop() : play(next))}>{playing ? 'Stop' : 'Play'}</button>
      <input type="range" value={volume} onChange={(e) => setVolume(e.target.valueAsNumber)} />
      <button onClick={() => setQueueOpen(!queueOpen)}>Queue</button>
    </footer>
  )
}
