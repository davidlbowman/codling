import { useEffect, useState } from 'react'

type Props = { seconds: number; onFinish(score: number): void; score: number }

export function QuizTimer({ seconds, onFinish, score }: Props) {
  const [left, setLeft] = useState(seconds)
  const [expired, setExpired] = useState(false)
  const [locked, setLocked] = useState(false)

  useEffect(() => {
    const id = setInterval(() => setLeft((n) => Math.max(0, n - 1)), 1000)
    return () => clearInterval(id)
  }, [])

  useEffect(() => { //~
    if (left === 0) setExpired(true)
  }, [left])

  useEffect(() => { //~
    if (expired) setLocked(true)
  }, [expired])

  useEffect(() => { //~
    if (locked) onFinish(score)
  }, [locked, onFinish, score])

  return <output aria-live="polite">{locked ? 'Time is up' : `${left}s`}</output>
}
