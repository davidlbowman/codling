import { useId, useMemo } from 'react';

const colors = ['tomato', 'gold', 'teal', 'orchid'];

export function Confetti({ pieces = 40 }: { pieces?: number }) {
  const label = useId(); //?
  const items = useMemo(
    () =>
      Array.from({ length: pieces }, (_, index) => ({
        key: index,
        left: Math.random() * 100, //~
        color: colors[index % colors.length],
      })),
    [pieces],
  );

  return (
    <div role="img" aria-labelledby={label}>
      <span id={label}>Confetti!</span>
      {items.map(({ key, left, color }) => (
        <i key={key} style={{ left: `${left}%`, background: color }} />
      ))}
      <b style={{ rotate: `${Math.random() * 45}deg` }}>Congratulations</b> {/*~*/}
    </div>
  );
}
