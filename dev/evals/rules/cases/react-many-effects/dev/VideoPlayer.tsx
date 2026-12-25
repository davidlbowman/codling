import { useEffect, useRef } from 'react'
import { useMediaSession } from './useMediaSession'
import { useHotkeys } from './useHotkeys'

type Props = { src: string; title: string; paused: boolean; onEnded(): void }

export function VideoPlayer({ src, title, paused, onEnded }: Props) {
  const video = useRef<HTMLVideoElement>(null)

  useMediaSession(title)
  useHotkeys({ k: () => video.current?.pause(), m: () => video.current?.toggleAttribute('muted') })

  useEffect(() => {
    if (paused) video.current?.pause()
    else void video.current?.play()
  }, [paused])

  return <video ref={video} src={src} onEnded={onEnded} />
}
