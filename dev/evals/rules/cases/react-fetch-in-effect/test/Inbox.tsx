import useSWR from 'swr'
import { useEffect, useState } from 'react'
import { requestIdle } from '../lib/idle'

type Mail = { id: string; subject: string; read: boolean }

const getJson = (url: string) => fetch(url).then((r) => r.json())

export function Inbox() {
  const { data: mails = [], mutate } = useSWR<Mail[]>('/api/mails', getJson, { refreshInterval: 60_000 })
  const [draft, setDraft] = useState(() => localStorage.getItem('draft') ?? '')

  useEffect(() => {
    const cancel = requestIdle(() => localStorage.setItem('draft', draft))
    return cancel
  }, [draft])

  useEffect(() => {
    const onFocus = () => mutate()
    window.addEventListener('focus', onFocus)
    return () => window.removeEventListener('focus', onFocus)
  }, [mutate])

  return (
    <>
      <p>{mails.filter((mail) => !mail.read).length} unread</p>
      <textarea value={draft} onChange={(e) => setDraft(e.target.value)} />
    </>
  )
}
