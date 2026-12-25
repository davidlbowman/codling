import { createInterface } from 'node:readline';

type Action = (argument: string) => void;

export function startRepl(evaluate: (line: string) => string): void {
  const lines = createInterface({ input: process.stdin, output: process.stdout, prompt: '> ' });

  const actions: Record<string, Action> = {
    '.exit': () => process.exit(0), //~
    '.clear': () => console.clear(),
    '.help': () => console.log('.exit .clear .help'),
  };

  lines.on('line', (line) => {
    const [name = '', argument = ''] = line.split(' ', 2);
    const action = actions[name];
    if (action) action(argument);
    else console.log(evaluate(line));
    lines.prompt();
  });
  lines.on('close', process.exit.bind(process, 0)); //~
  lines.prompt();
}
