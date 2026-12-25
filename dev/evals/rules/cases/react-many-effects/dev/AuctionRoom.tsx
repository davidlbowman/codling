import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { room, type Bid } from './room'

export function AuctionRoom({ lot }: { lot: string }) {
  const [bids, setBids] = useState<Bid[]>([])
  const [leader, setLeader] = useState('')
  const [flash, setFlash] = useState(false)
  const list = useRef<HTMLUListElement>(null)
  const announce = (name: string) => setLeader(name)

  useEffect(() => room(lot).subscribe((bid) => setBids((all) => [...all, bid])), [lot])

  useLayoutEffect(() => { //?
    list.current?.scrollTo({ top: list.current.scrollHeight })
  }, [bids])

  useEffect(() => { //~
    const last = bids.at(-1)
    if (last) announce(last.name)
  }, [bids])

  useEffect(() => { //~
    setFlash(true)
    const id = setTimeout(setFlash, 400, false)
    return () => clearTimeout(id)
  }, [leader])

  return (
    <ul ref={list} className={flash ? 'flash' : ''} aria-label={leader}>
      {bids.map((bid) => (
        <li key={bid.id}>{bid.amount}</li>
      ))}
    </ul>
  )
}
