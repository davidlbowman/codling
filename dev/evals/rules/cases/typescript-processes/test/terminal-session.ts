import * as pty from 'node-pty';
import { x } from 'tinyexec';
import shelljs from 'shelljs';

export class TerminalSession {
  private readonly terminal: pty.IPty;

  constructor(shell: string, cwd: string, onData: (data: string) => void) {
    this.terminal = pty.spawn(shell, [], { name: 'xterm-256color', cols: 100, rows: 30, cwd }); //~
    this.terminal.onData(onData);
  }

  type(text: string): void {
    this.terminal.write(text);
  }

  resize(columns: number, rows: number): void {
    this.terminal.resize(columns, rows);
  }
}

export async function shellVersion(shell: string): Promise<string> {
  const { stdout } = await x(shell, ['--version']); //~
  return stdout.split('\n')[0] ?? shell;
}

export const listScreens = () => shelljs.exec('screen -ls', { silent: true }).stdout; //~

export const hasScreen = () => shelljs.which('screen') !== null;
