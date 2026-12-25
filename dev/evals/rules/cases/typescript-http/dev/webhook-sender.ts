import { request } from 'node:https';
import { createHmac } from 'node:crypto';
import * as http from 'node:http';

export interface Hook {
  url: URL;
  secret: string;
}

const sign = (secret: string, body: string) => createHmac('sha256', secret).update(body).digest('hex');

const keepAlive = new http.Agent({ keepAlive: true }); //?

export function send({ url, secret }: Hook, event: object): Promise<number> {
  const body = JSON.stringify(event);
  const send = url.protocol === 'http:' ? http.request : request; //?
  return new Promise((resolve, reject) => {
    const outgoing = send( //~
      url,
      {
        method: 'POST',
        agent: url.protocol === 'http:' ? keepAlive : undefined,
        headers: { 'x-signature': sign(secret, body) },
      },
      (response) => {
        response.resume();
        resolve(response.statusCode ?? 0);
      },
    );
    outgoing.on('error', reject);
    outgoing.end(body); //?
  });
}

export const isUp = (url: URL) =>
  new Promise<boolean>((resolve) => {
    http.get(url, (response) => resolve(response.statusCode === 200)).on('error', () => resolve(false)); //~
  });
