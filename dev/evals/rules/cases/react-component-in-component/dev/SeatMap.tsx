import * as React from 'react'

type Seat = { row: number; col: number; taken: boolean }

export const SeatMap = React.memo(function SeatMap(props: { seats: Seat[]; onPick(seat: Seat): void }) {
  const { seats, onPick } = props
  const [hovered, setHovered] = React.useState<Seat>()

  const SeatButton = React.forwardRef<HTMLButtonElement, { seat: Seat }>(({ seat }, ref) => ( //~
    <button
      ref={ref}
      disabled={seat.taken}
      onMouseEnter={() => setHovered(seat)}
      onClick={() => onPick(seat)}
    >
      {seat.row}-{seat.col}
    </button>
  ))

  const Legend = React.memo(() => <small>{hovered ? `Row ${hovered.row}` : 'Pick a seat'}</small>) //~

  return (
    <div role="grid">
      {seats.map((seat) => (
        <SeatButton key={`${seat.row}:${seat.col}`} seat={seat} />
      ))}
      <Legend />
    </div>
  )
})
