import { createServer, type IncomingMessage, type ServerResponse, STATUS_CODES } from 'node:http';

type Check = () => Promise<boolean>;

const checks = new Map<string, Check>();

export const addCheck = (name: string, check: Check) => checks.set(name, check);

async function answer(request: IncomingMessage, response: ServerResponse): Promise<void> {
  const { pathname } = new URL(request.url ?? '/', 'http://localhost');
  if (pathname !== '/healthz') {
    response.writeHead(404).end(STATUS_CODES[404]);
    return;
  }
  const results = await Promise.all(
    [...checks].map(async ([name, check]) => [name, await check()] as const),
  );
  const healthy = results.every(([, ok]) => ok);
  response.writeHead(healthy ? 200 : 503, { 'content-type': 'application/json' });
  response.end(JSON.stringify(Object.fromEntries(results)));
}

export function listen(port: number) {
  return createServer((request, response) => void answer(request, response)).listen(port);
}
