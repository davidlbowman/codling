import { fork, type ChildProcess } from 'node:child_process';

export class Builder {
  private child?: ChildProcess;

  constructor(private readonly script: string) {}

  restart(): void {
    if (this.child?.pid) process.kill(this.child.pid, 'SIGTERM');
    this.child = fork(this.script);
    this.child.on('exit', (code) => {
      if (code) console.warn(`The build ended with ${code}`);
    });
  }

  stop(): Promise<void> {
    const child = this.child;
    if (!child || child.exitCode !== null) return Promise.resolve();
    return new Promise((resolve) => {
      child.once('exit', () => resolve());
      child.kill();
    });
  }
}

export function report(failures: number): void {
  if (failures > 0) process.exitCode = 1; //?
  process.on('exit', () => console.log(`${failures} builds failed`));
}
