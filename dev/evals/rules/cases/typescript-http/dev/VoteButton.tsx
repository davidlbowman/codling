import { useState } from 'react';

export function VoteButton({ poll, option }: { poll: string; option: string }) {
  const [state, setState] = useState<'idle' | 'sending' | 'sent' | 'failed'>('idle');

  const vote = async () => {
    setState('sending');
    const { ok } = await globalThis.fetch(`/api/polls/${poll}/votes`, { //~
      method: 'POST',
      body: new URLSearchParams({ option }),
    });
    setState(ok ? 'sent' : 'failed');
  };

  return (
    <div onMouseEnter={() => void fetch(`/api/polls/${poll}`, { priority: 'low' })}> {/*~*/}
      <button onClick={vote} disabled={state === 'sending' || state === 'sent'}>
        {state === 'sent' ? 'Thanks' : 'Vote'}
      </button>
      <a href={`/api/polls/${poll}/results`}>Results</a>
    </div>
  );
}
