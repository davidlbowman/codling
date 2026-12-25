import { useEffect, type ReactNode } from 'react'
import { connectAnalytics } from '../analytics'

type Props = { theme: 'light' | 'dark'; locale: string; title: string; children: ReactNode }

export function AppShell({ theme, locale, title, children }: Props) {
  useEffect(() => {
    document.documentElement.dataset.theme = theme
  }, [theme])

  useEffect(() => {
    document.documentElement.lang = locale
  }, [locale])

  useEffect(() => {
    document.title = title
  }, [title])

  useEffect(() => { //?
    const stop = connectAnalytics()
    return stop
  }, [])

  useEffect(() => { //?
    const lost = () => document.body.classList.add('offline')
    window.addEventListener('offline', lost)
    return () => window.removeEventListener('offline', lost)
  }, [])

  return <div className="shell">{children}</div>
}
