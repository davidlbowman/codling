export interface Entry {
  command: string;
  output: string;
}

type Command = (args: string[]) => string;

/** The console that players open with the ^ key. */
export class GameConsole {
  readonly history: Entry[] = [];

  constructor(private readonly commands: Map<string, Command>) {}

  log(output: string): void {
    this.history.push({ command: '', output });
  }

  run(input: string): string {
    const [name = '', ...args] = input.trim().split(/\s+/);
    const command = this.commands.get(name);
    const output = command ? command(args) : `Unknown command: ${name}`;
    this.history.push({ command: input, output });
    return output;
  }
}

export function openConsole(commands: Map<string, Command>): GameConsole {
  const console = new GameConsole(commands);
  console.log('Type help to see all commands');
  return console;
}
