type Reply = { id: number; value?: unknown; error?: string };
type Waiting = {
  resolve: (value: unknown) => void;
  reject: (reason?: unknown) => void;
};

export class WorkerClient {
  private next = 0;
  private readonly waiting = new Map<number, Waiting>();

  constructor(private readonly worker: Worker) {
    worker.addEventListener('message', (event: MessageEvent<Reply>) => {
      const { id, value, error } = event.data;
      const call = this.waiting.get(id);
      this.waiting.delete(id);
      if (error !== undefined) call?.reject(error); //~
      else call?.resolve(value);
    });
  }

  call(method: string, ...args: unknown[]): Promise<unknown> {
    const id = this.next++;
    return new Promise((resolve, reject) => {
      this.waiting.set(id, { resolve, reject });
      this.worker.postMessage({ id, method, args });
    });
  }

  stop(): void {
    this.worker.terminate();
    for (const { reject } of this.waiting.values()) {
      reject({ stopped: true }); //~
    }
    this.waiting.clear();
  }
}
