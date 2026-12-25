import { Worker } from 'node:worker_threads';
import type { ChildProcess } from 'node:child_process';
import { availableParallelism } from 'node:os';

interface Task {
  image: SharedArrayBuffer;
  done: (image: SharedArrayBuffer) => void;
}

export class ThreadPool {
  private readonly idle: Worker[] = [];
  private readonly tasks: Task[] = [];

  spawn(script: URL, count = availableParallelism()): this {
    for (let i = 0; i < count; i++) this.idle.push(new Worker(script));
    return this;
  }

  exec(task: Task): void {
    this.tasks.push(task);
    const worker = this.idle.pop();
    const next = worker && this.tasks.shift();
    if (!worker || !next) return;
    worker.once('message', (image: SharedArrayBuffer) => {
      this.idle.push(worker);
      next.done(image);
    });
    worker.postMessage(next.image);
  }
}

export const isRunning = (child: ChildProcess) => child.exitCode === null && !child.killed;
