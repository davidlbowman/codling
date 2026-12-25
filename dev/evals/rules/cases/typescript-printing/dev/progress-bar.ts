import { stdout } from 'node:process';

const WIDTH = 30;

export class ProgressBar {
  private done = 0;

  constructor(private readonly total: number, private readonly label: string) {}

  advance(by = 1): void {
    this.done = Math.min(this.total, this.done + by);
    const filled = Math.round((this.done / this.total) * WIDTH);
    const bar = '█'.repeat(filled).padEnd(WIDTH, '░');
    process.stdout.write(`\r${this.label} ${bar} ${this.done}/${this.total}`); //~
    if (this.done === this.total) stdout.write('\n'); //~
  }
}

export function warn(text: string): void {
  process.stderr.write(`warning: ${text}\n`); //~
}
