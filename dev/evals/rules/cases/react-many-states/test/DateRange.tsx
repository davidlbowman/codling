import { useState, type Dispatch, type SetStateAction } from 'react'
import { addDays, isAfter } from 'date-fns'
import { Calendar } from '../ui/Calendar'

function shift(set: Dispatch<SetStateAction<Date>>, days: number) {
  set((date) => addDays(date, days))
}

export function DateRange({ today }: { today: Date }) {
  const [from, setFrom] = useState(today)
  const [to, setTo] = useState(() => addDays(today, 7)) //~

  const pickFrom = (date: Date) => {
    setFrom(date)
    if (isAfter(date, to)) setTo(addDays(date, 1))
  }
  const nextWeek = () => [setFrom, setTo].forEach((set) => shift(set, 7))

  return (
    <div>
      <Calendar value={from} onChange={pickFrom} />
      <Calendar value={to} min={from} onChange={setTo} />
      <button onClick={nextWeek}>Next week</button>
    </div>
  )
}
