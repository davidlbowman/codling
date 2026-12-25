export type Shell = 'bash' | 'fish' | 'powershell';

const safe = /^[\w@%+=:,./-]+$/;

export function quote(argument: string, shell: Shell): string {
  if (safe.test(argument)) return argument;
  if (shell === 'powershell') return `'${argument.replaceAll("'", "''")}'`;
  return `'${argument.replaceAll("'", `'\\''`)}'`;
}

export const commandLine = (program: string, args: string[], shell: Shell) =>
  [program, ...args].map((argument) => quote(argument, shell)).join(' ');

export const examples = [
  "execSync('git status')",
  commandLine('git', ['commit', '-m', "it's done"], 'bash'),
  commandLine('docker', ['run', '--rm', 'hello world'], 'fish'),
];

export function toMarkdown(commands: string[]): string {
  return ['```sh', ...commands.map((command) => `$ ${command}`), '```'].join('\n');
}
