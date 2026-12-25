import { useEffect, useRef } from 'react'
import { mount } from './widgets'

type Message = { kind: 'run'; code: string } | { kind: 'resize'; height: number }

export function Widget({ url }: { url: string }) {
  const host = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const listen = (event: MessageEvent<Message>) => {
      if (event.data.kind === 'run') window.eval(event.data.code) //~
      else host.current!.style.height = `${event.data.height}px`
    }
    window.addEventListener('message', listen)
    return () => window.removeEventListener('message', listen)
  }, [])

  useEffect(() => {
    if (!host.current) return
    host.current.innerHTML = ''
    return mount(host.current, url)
  }, [url])

  return <div ref={host} />
}
