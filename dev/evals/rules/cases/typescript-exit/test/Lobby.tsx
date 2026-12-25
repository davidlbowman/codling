import { useState } from 'react';

interface Props {
  room: string;
  exit: (room: string) => Promise<void>;
}

export function Lobby({ room, exit }: Props) {
  const [leaving, setLeaving] = useState(false);

  async function handleExit() {
    setLeaving(true);
    await exit(room);
    window.close(); //?
  }

  return (
    <section aria-busy={leaving}>
      <h2>Room {room}</h2>
      <p>Type exit(0) or press the button to leave.</p>
      <button onClick={handleExit} disabled={leaving}>
        Exit
      </button>
    </section>
  );
}
