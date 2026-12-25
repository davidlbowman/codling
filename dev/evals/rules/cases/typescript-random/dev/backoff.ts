const { random, floor, min } = Math; //?

type Wait = (ms: number) => Promise<void>;

export interface Policy {
  tries: number;
  base: number;
  cap: number;
}

function delay(attempt: number, { base, cap }: Policy): number {
  const longest = min(cap, base * 2 ** attempt);
  return floor(random() * longest); //~
}

export async function retry<T>(work: () => Promise<T>, policy: Policy, wait: Wait): Promise<T> {
  for (let attempt = 0; ; attempt++) {
    try {
      return await work();
    } catch (error) {
      if (attempt + 1 >= policy.tries) throw error;
      await wait(delay(attempt, policy));
    }
  }
}

export const sometimes = (share: number, roll = Math.random) => roll() < share; //?
