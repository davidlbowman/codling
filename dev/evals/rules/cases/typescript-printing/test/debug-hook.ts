import { useEffect, useRef } from 'react';

type Method = 'log' | 'info' | 'warn';

export function useWhyRendered(name: string, props: Record<string, unknown>, method: Method = 'log') {
  const previous = useRef(props);

  useEffect(() => {
    const changed = Object.keys(props).filter((key) => props[key] !== previous.current[key]);
    if (changed.length > 0) console[method](name, changed); //~
    previous.current = props;
  });
}

export function useMounted(name: string) {
  useEffect(() => {
    window.console.groupCollapsed(name); //~
    return () => window.console.groupEnd(); //?
  }, [name]);
}

export function useTitle(title: string) {
  useEffect(() => {
    document.title = title;
  }, [title]);
}
