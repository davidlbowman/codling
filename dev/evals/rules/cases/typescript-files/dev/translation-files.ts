import fse from 'fs-extra';
import glob from 'fast-glob';
import { basename } from 'node:path';

type Messages = Record<string, string>;

export async function loadMessages(root: string): Promise<Map<string, Messages>> {
  const files = await glob('**/messages.*.json', { cwd: root, absolute: true }); //~
  const entries = files.map(async (file): Promise<[string, Messages]> => {
    const language = basename(file, '.json').split('.')[1] ?? 'en';
    return [language, await fse.readJson(file)]; //~
  });
  return new Map(await Promise.all(entries));
}

export async function backUp(root: string, target: string): Promise<void> {
  await fse.emptyDir(target); //~
  await fse.copy(root, target, { filter: (file) => !file.includes('node_modules') }); //~
}

export const missing = (all: Map<string, Messages>, language: string) =>
  Object.keys(all.get('en') ?? {}).filter((key) => !(key in (all.get(language) ?? {})));
