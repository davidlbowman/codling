import { useEffect, useState } from 'react';

const base = import.meta.env.VITE_API_URL; //~

interface Props {
  check: (address: string) => Promise<boolean>;
}

export function ApiStatus({ check }: Props) {
  const [up, setUp] = useState<boolean>();

  useEffect(() => {
    check(`${base}/health`).then(setUp, () => setUp(false));
  }, [check]);

  return (
    <footer>
      <span>{up === undefined ? 'checking' : up ? 'all good' : 'down'}</span>
      {import.meta.env.DEV && <code>{base}</code>} {/*~*/}
      <small>Version {process.env.NEXT_PUBLIC_VERSION}</small> {/*~*/}
    </footer>
  );
}
