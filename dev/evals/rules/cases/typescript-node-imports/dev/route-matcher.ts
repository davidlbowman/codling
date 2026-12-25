import { match } from 'path-to-regexp';
import AES from 'crypto-js/aes';
import fse from 'fs-extra';
import { parse } from './url';
import { join } from '../path';
import type { Handler } from '~/http';

// The router used to sit on top of 'http' and 'url'. Now it only knows strings.
export interface Route {
  pattern: string;
  handler: Handler;
}

export function find(routes: Route[], address: string) {
  const { pathname } = parse(address);
  for (const { pattern, handler } of routes) {
    const found = match(pattern)(pathname);
    if (found) return { handler, params: found.params };
  }
  return undefined;
}

export async function loadRoutes(directory: string, key: string): Promise<string[]> {
  const encrypted: string = await fse.readJson(join(directory, 'routes.json'));
  return AES.decrypt(encrypted, key).toString().split('\n');
}
