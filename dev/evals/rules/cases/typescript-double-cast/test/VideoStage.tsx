import { useEffect, useRef } from 'react'
import Hls from 'hls.js'

type Fullscreen = { webkitEnterFullscreen(): void }

export function VideoStage({ src }: { src: string }) {
  const video = useRef<HTMLVideoElement>(null)

  useEffect(() => {
    if (!video.current) return
    const hls = new Hls()
    hls.loadSource(src)
    hls.attachMedia(video.current)
    return () => hls.destroy()
  }, [src])

  return (
    <div>
      <video ref={video} />
      <button
        onClick={() => {
          const player = video.current as object as Fullscreen //~
          player.webkitEnterFullscreen()
        }}
      >
        Full screen
      </button>
    </div>
  )
}
