import { useEffect, useRef, useState } from 'react'
import { fetchTeamColors } from './colors'

type Score = { home: number; away: number }

export function LiveScore({ matchId, home }: { matchId: string; home: string }) {
  const [score, setScore] = useState<Score>({ home: 0, away: 0 })
  const board = useRef<HTMLDivElement>(null)

  // The server pushes scores, so there is nothing to fetch('/scores') again and again.
  useEffect(() => {
    const socket = new WebSocket(`wss://live.example.com/matches/${matchId}`)
    socket.onmessage = (event) => setScore(JSON.parse(event.data))
    return () => socket.close()
  }, [matchId])

  useEffect(() => {
    const { primary } = fetchTeamColors(home)
    board.current?.style.setProperty('--team', primary)
  }, [home])

  return (
    <div ref={board}>
      {score.home} : {score.away}
    </div>
  )
}
