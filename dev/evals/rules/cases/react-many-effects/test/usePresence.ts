import { useEffect, useRef, useState } from 'react'
import { channel } from '../realtime'

export function usePresence(documentId: string, me: string) {
  const [others, setOthers] = useState<string[]>([])
  const connection = useRef<ReturnType<typeof channel> | null>(null)

  useEffect(() => {
    const opened = channel(documentId)
    connection.current = opened
    opened.on('presence', (names: string[]) => setOthers(names.filter((name) => name !== me)))
    return () => opened.close()
  }, [documentId, me])

  useEffect(() => {
    const beat = setInterval(() => connection.current?.send('alive'), 5000)
    return () => clearInterval(beat)
  }, [])

  return others
}
