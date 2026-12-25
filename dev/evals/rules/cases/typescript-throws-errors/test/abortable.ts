export function abortable<T>(work: Promise<T>, signal: AbortSignal): Promise<T> {
  if (signal.aborted) return Promise.reject(signal.reason); //?
  return new Promise<T>((resolve, reject) => {
    const stop = () => reject(signal.reason); //?
    signal.addEventListener('abort', stop, { once: true });
    work.then(resolve, reject).finally(() => signal.removeEventListener('abort', stop));
  });
}

export class Search {
  private controller = new AbortController();

  constructor(private readonly run: (query: string, signal: AbortSignal) => Promise<string[]>) {}

  async find(query: string): Promise<string[]> {
    this.controller.abort('A newer search started'); //?
    this.controller = new AbortController();
    const results = await abortable(this.run(query, this.controller.signal), this.controller.signal);
    if (results.length === 0) throw void 0; //~
    return results;
  }

  cancel(): void {
    this.controller.abort(new DOMException('Cancelled', 'AbortError'));
  }
}
