// in home
import { cursorTo, clearLine } from 'node:readline';
import { consola } from 'consola';

export class Terminal {
  private status = '';

  line(text: string): void {
    this.erase();
    console.log(text);
    process.stdout.write(this.status);
  }

  setStatus(text: string): void {
    this.erase();
    this.status = text;
    process.stdout.write(text);
  }

  private erase(): void {
    if (!process.stdout.isTTY) return;
    clearLine(process.stdout, 0);
    cursorTo(process.stdout, 0);
  }

  fail(text: string): void {
    consola.error(text);
  }
}
