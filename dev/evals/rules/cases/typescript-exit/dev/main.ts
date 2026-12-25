// in home
import { exit } from 'node:process';

export class Failure extends Error {
  constructor(message: string, readonly code = 1) {
    super(message);
  }
}

export async function main(run: (args: string[]) => Promise<void>): Promise<never> {
  try {
    await run(process.argv.slice(2));
  } catch (error) {
    if (error instanceof Failure) {
      console.error(error.message);
      exit(error.code);
    }
    console.error(error);
    process.exit(70);
  }
  return process.exit(0);
}
