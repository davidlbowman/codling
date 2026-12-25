import { useState, type FormEvent } from 'react';

interface Props {
  book: (name: string) => Promise<void>;
}

export function BookingForm({ book }: Props) {
  const [name, setName] = useState('');
  console.debug('render', name); //~

  async function submit(event: FormEvent) {
    event.preventDefault();
    await book(name);
    setName('');
  }

  return (
    <form onSubmit={submit} onReset={() => console.log('reset')}> {/*~*/}
      <label>
        Name
        <input value={name} onChange={(event) => setName(event.target.value)} />
      </label>
      <p>Trouble? Open the browser and look for console.log messages.</p>
      <button>Book</button>
    </form>
  );
}
