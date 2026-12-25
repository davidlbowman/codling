import { connect } from 'tls';
import { createServer } from 'http';
import type { AddressInfo } from 'net';
import { afterAll, beforeAll, expect, it } from 'vitest';
import { daysLeft } from './tls-check';

const server = createServer((_request, response) => response.end('ok'));

beforeAll(() => new Promise<void>((resolve) => server.listen(0, resolve)));
afterAll(() => void server.close());

it('counts the days until a certificate runs out', () => {
  expect(daysLeft('2026-03-10T00:00:00Z', new Date('2026-03-01T00:00:00Z'))).toBe(9);
});

it('gives up when there is no TLS', async () => {
  const { port } = server.address() as AddressInfo;
  const socket = connect({ port });
  await expect(new Promise((_, reject) => socket.on('error', reject))).rejects.toThrow();
});
