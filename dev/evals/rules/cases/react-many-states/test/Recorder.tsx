import { useRef, useState } from 'preact/hooks'

export function Recorder({ onClip }: { onClip(clip: Blob): void }) {
  const media = useRef<MediaRecorder>()
  const [status, setStatus] = useState<'idle' | 'recording' | 'paused'>('idle')
  const [paused, setPaused] = useState(false) //~
  const [startedAt, setStartedAt] = useState<number>() //~
  const [label, setLabel] = useState('')

  async function start() {
    media.current = new MediaRecorder(await navigator.mediaDevices.getUserMedia({ audio: true }))
    media.current.ondataavailable = (event) => onClip(event.data)
    media.current.start()
    setStatus('recording')
    setPaused(false)
    setStartedAt(Date.now())
  }

  function pause() {
    media.current?.pause()
    setStatus('paused')
    setPaused(true)
  }

  return (
    <div>
      <input value={label} onInput={(e) => setLabel(e.currentTarget.value)} />
      <button onClick={status === 'idle' ? start : pause}>{paused ? 'Paused' : status}</button>
      {startedAt && <time>{new Date(startedAt).toLocaleTimeString()}</time>}
    </div>
  )
}
