import type { Server } from 'node:http';

type Close = () => Promise<void>;

export function closeOnSignal(server: Server, others: Close[]): void {
  const stop = async (signal: NodeJS.Signals) => {
    server.close();
    const force = setTimeout(() => process.exit(1), 10_000); //~
    await Promise.allSettled(others.map((close) => close()));
    clearTimeout(force);
    console.log(`Stopped after ${signal}`);
    process.exit(); //~
  };
  process.once('SIGTERM', stop);
  process.once('SIGINT', stop);
}

process.on('uncaughtException', (error) => {
  console.error(error);
  process.abort(); //~
});
