import * as React from 'react';
import { Hall } from './hall'; //~
import { Seat } from './Seat';
import { SeatState } from './seat-state';
import { useBooking } from './use-booking';

type SeatProps = React.ComponentProps<typeof Seat>;

export function SeatPicker({ hall, onPick }: { hall: Hall; onPick: SeatProps['onClick'] }) {
  const [hovered, setHovered] = React.useState<string>();
  const { taken } = useBooking(hall.id);

  return (
    <div role="grid" aria-label={hall.name}>
      {hall.seats.map((seat) => (
        <Seat
          key={seat.id}
          state={taken.has(seat.id) ? SeatState.Taken : SeatState.Free}
          highlighted={hovered === seat.id}
          onMouseEnter={() => setHovered(seat.id)}
          onClick={onPick}
        />
      ))}
    </div>
  );
}
