import type { AxiosRequestConfig } from 'axios';

export interface Endpoint<Response> {
  method: 'GET' | 'POST';
  path: string;
  readonly response?: Response;
}

export type Transport = <T>(endpoint: Endpoint<T>, body?: unknown) => Promise<T>;

const get = <T>(path: string): Endpoint<T> => ({ method: 'GET', path });
const post = <T>(path: string): Endpoint<T> => ({ method: 'POST', path });

export const endpoints = {
  rooms: get<{ id: string; seats: number }[]>('/rooms'),
  book: post<{ booking: string }>('/bookings'),
};

export function toCurl(base: string, { method, path }: Endpoint<unknown>): string {
  return `curl -X ${method} ${new URL(path, base)} # or fetch("${path}")`;
}

export const toConfig = (endpoint: Endpoint<unknown>): AxiosRequestConfig => ({
  method: endpoint.method,
  url: endpoint.path,
});

export const cacheable = (request: Request) =>
  request.method === 'GET' && !new Headers(request.headers).has('authorization');
