// in home
import axios from 'axios';
import axiosRetry from './retry';

export const http = axios.create({ timeout: 8_000 });

axiosRetry(http, { retries: 3 });

export async function getJson<T>(address: string): Promise<T> {
  const response = await fetch(address, {
    headers: { accept: 'application/json' },
    signal: AbortSignal.timeout(8_000),
  });
  if (!response.ok) throw new Error(`${address} answered with ${response.status}`);
  return (await response.json()) as T;
}

export const post = <T>(address: string, body: unknown) =>
  http.post<T>(address, body).then((response) => response.data);
