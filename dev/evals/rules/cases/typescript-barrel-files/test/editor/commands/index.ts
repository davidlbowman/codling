import { bold } from './bold';
import { insertTable } from './insert-table';
import { link } from './link';
import type { Command, EditorState } from '../types';

const registry = new Map<string, Command>();

for (const command of [bold, link, insertTable]) {
  registry.set(command.id, command);
}

export function run(id: string, state: EditorState): EditorState {
  const command = registry.get(id);
  if (!command) throw new Error(`There is no command called ${id}`);
  return command.isEnabled(state) ? command.apply(state) : state;
}

export function shortcuts(): Array<[keys: string, id: string]> {
  return [...registry.values()].flatMap((command) =>
    command.keys ? [[command.keys, command.id] as [string, string]] : [],
  );
}
