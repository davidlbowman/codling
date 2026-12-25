import Editor from './editor'; //~
import { schema } from './schema'; //~
import * as commands from './commands'; //~
import { version } from './version';

export type NodeName = keyof typeof schema.nodes;
export type CommandName = keyof typeof commands;

export interface PluginContext {
  editor: Editor;
  run(command: CommandName): boolean;
}

export abstract class Plugin {
  abstract readonly name: string;
  readonly builtFor = version;

  handles(_node: NodeName): boolean {
    return false;
  }

  abstract activate(context: PluginContext): void;
}

export function definePlugin(plugin: Plugin): Plugin {
  if (!plugin.name) throw new Error('A plugin needs a name');
  return plugin;
}
