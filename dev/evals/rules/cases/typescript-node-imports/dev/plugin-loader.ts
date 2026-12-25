import { pathToFileURL } from 'node:url';
import type { Plugin } from './types';

let os: typeof import('os') | undefined; //~

export async function loadPlugin(file: string): Promise<Plugin> {
  const { access } = await import('fs/promises'); //~
  await access(file);
  const module: { default: Plugin } = await import(pathToFileURL(file).href);
  return module.default;
}

export async function pluginDirectories(): Promise<string[]> {
  os ??= await import('node:os');
  const { join } = await import("path"); //~
  return [
    join(os.homedir(), '.sprout', 'plugins'),
    join(process.cwd(), 'plugins'),
  ];
}
