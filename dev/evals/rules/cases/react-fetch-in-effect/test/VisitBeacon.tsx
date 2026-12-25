import { useEffect } from 'react'
import { usePathname } from 'next/navigation'

export function VisitBeacon({ siteId }: { siteId: string }) {
  const pathname = usePathname()

  useEffect(() => { //?
    void fetch('/collect', {
      method: 'POST',
      keepalive: true,
      body: JSON.stringify({ siteId, pathname }),
    })
  }, [siteId, pathname])

  useEffect(() => {
    const leave = () => navigator.sendBeacon('/collect', JSON.stringify({ siteId, left: true }))
    window.addEventListener('pagehide', leave)
    return () => window.removeEventListener('pagehide', leave)
  }, [siteId])

  return null
}
