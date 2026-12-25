import { watch } from 'chokidar';
import type { PathLike } from 'node:fs';

const fs = require('node:fs') as typeof import('node:fs');

export type Listener = (content: string) => void;

export function onChange(file: string, listener: Listener): () => Promise<void> {
  const watcher = watch(file, { ignoreInitial: true }); //~
  watcher.on('change', (changed) => listener(contentOf(changed)));
  return () => watcher.close();
}

function contentOf(file: PathLike): string {
  try {
    return fs.readFileSync(file, 'utf8'); //~
  } catch {
    return '';
  }
}

export function debounce(listener: Listener, ms: number): Listener {
  let timer: ReturnType<typeof setTimeout>;
  return (content) => {
    clearTimeout(timer);
    timer = setTimeout(() => listener(content), ms);
  };
}
