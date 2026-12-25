export interface Probe {
  name: string;
  check(): Promise<boolean>;
}

type Bail = (code?: number) => never;

const bail: Bail = Deno.exit; //?

export async function watch(probes: Probe[], limit: number): Promise<void> {
  let failures = 0;
  for (;;) {
    const results = await Promise.all(probes.map((probe) => probe.check()));
    failures = results.every(Boolean) ? 0 : failures + 1;
    if (failures > limit) Deno.exit(failures); //~
    await new Promise((resolve) => setTimeout(resolve, 5_000));
  }
}

export function once(probe: Probe): Promise<void> {
  return probe.check().then((healthy) => {
    if (!healthy) bail(1); //~
  });
}
