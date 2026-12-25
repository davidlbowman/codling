type Verdict = { name: string; license: string; ok: boolean };

const allowed = new Set(['MIT', 'ISC', 'Apache-2.0', 'BSD-3-Clause']);

const { exit, argv } = process; //?

export function verdicts(licenses: Record<string, string>): Verdict[] {
  return Object.entries(licenses).map(([name, license]) => ({
    name,
    license,
    ok: allowed.has(license),
  }));
}

export async function enforce(load: () => Promise<Record<string, string>>): Promise<void> {
  const bad = verdicts(await load()).filter((verdict) => !verdict.ok);
  if (bad.length === 0) return;
  console.table(bad);
  if (argv.includes('--strict')) exit(1); //~
}

export const enforceOrDie = (load: () => Promise<Record<string, string>>) =>
  enforce(load).catch(() => globalThis.process.exit(4)); //~
