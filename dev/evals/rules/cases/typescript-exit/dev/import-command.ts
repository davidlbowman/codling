import { parseArgs } from 'node:util';

export type Importer = (file: string, dryRun: boolean) => Promise<number>;

const usage = 'usage: import [--dry-run] <file>';

export async function importCommand(args: string[], run: Importer): Promise<void> {
  const { values, positionals } = parseArgs({
    args,
    allowPositionals: true,
    options: { 'dry-run': { type: 'boolean', default: false } },
  });
  const [file] = positionals;
  if (!file) {
    console.error(usage);
    process.exit(2); //~
  }
  try {
    const count = await run(file, values['dry-run']);
    console.log(`Imported ${count} members`);
  } catch (error) {
    console.error(error);
    process.exit(1); //~
  }
}
