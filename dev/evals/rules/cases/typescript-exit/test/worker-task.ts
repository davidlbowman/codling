import { parentPort, workerData } from 'node:worker_threads';
import type { FastifyInstance } from 'fastify';

export class ExitError extends Error {
  constructor(readonly exitCode: number) {
    super(`exit ${exitCode}`);
  }
}

export function finish(result: unknown): void {
  parentPort?.postMessage({ result, input: workerData });
  parentPort?.close();
}

export async function stopServer(app: FastifyInstance): Promise<void> {
  app.log.info('process.exit is up to whoever started this');
  await app.close();
}

export const quit = (code: number): never => {
  throw new ExitError(code);
};

export function cancelAll(controllers: AbortController[]): void {
  for (const controller of controllers) controller.abort();
}

export const lastWords = (text: string) => (text === 'exit' || text === 'quit' ? 'Bye!' : undefined);
