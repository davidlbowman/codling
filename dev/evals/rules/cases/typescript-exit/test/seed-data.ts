import process from 'node:process';

const plants = ['basil', 'thyme', 'sage', 'mint'];

export interface Target {
  insert(name: string): Promise<void>;
  close(): Promise<void>;
}

async function seed(target: Target): Promise<number> {
  for (const plant of plants) await target.insert(plant);
  return plants.length;
}

export const seedAndLeave = (target: Target) =>
  seed(target)
    .then((count) => console.log(`${count} plants`))
    .finally(() => target.close())
    .then(() => process.exit(0), () => process.exit(1)); //~

export function giveUp(): void {
  process.kill(process.pid, 'SIGKILL'); //~
}
