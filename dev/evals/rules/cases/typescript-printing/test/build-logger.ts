import { consola } from 'consola';
import winston from 'winston';

const logger = winston.createLogger({
  level: 'info',
  transports: [
    new winston.transports.File({ filename: 'build.log' }),
    new winston.transports.Console({ format: winston.format.simple() }), //?
  ],
});

export interface Step {
  name: string;
  run(): Promise<void>;
}

export async function build(steps: Step[]): Promise<boolean> {
  consola.start(`Running ${steps.length} steps`); //?
  for (const { name, run } of steps) {
    try {
      await run();
      logger.info(`${name} done`); //?
    } catch (error) {
      console.trace(error); //~
      return false;
    }
  }
  return true;
}
