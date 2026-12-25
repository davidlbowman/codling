import { useState } from 'react'
import { useForm } from 'react-hook-form'
import { DayPicker } from 'react-day-picker'

type Booking = { guests: number; from: string; to: string; breakfast: boolean; notes: string }

export function RoomBooking({ onBook }: { onBook(booking: Booking): Promise<void> }) {
  const { register, handleSubmit, reset, formState } = useForm<Booking>({
    defaultValues: { guests: 2, from: '', to: '', breakfast: true, notes: '' },
  })
  const [month, setMonth] = useState(() => new Date())

  return (
    <form onSubmit={handleSubmit(onBook)}>
      <DayPicker month={month} onMonthChange={setMonth} />
      <input type="number" {...register('guests', { valueAsNumber: true })} />
      <input type="date" {...register('from')} />
      <input type="date" {...register('to')} />
      <input type="checkbox" {...register('breakfast')} />
      <textarea {...register('notes')} />
      <button disabled={formState.isSubmitting}>Book</button>
      <button type="button" onClick={() => reset()}>
        Start over
      </button>
    </form>
  )
}
