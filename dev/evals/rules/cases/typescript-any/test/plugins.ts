export interface Plugin<Options = unknown> {
  name: string
  setup(options: Options): void | Promise<void>
}

const loaded = new Map<string, Plugin<any>>() //~

export function define<Options>(plugin: Plugin<Options>): Plugin<Options> {
  loaded.set(plugin.name, plugin)
  return plugin
}

export async function loadPlugin(path: string): Promise<Plugin> {
  const module: unknown = await import(path)
  if (typeof module === 'object' && module && 'default' in module && isPlugin(module.default)) {
    return module.default
  }
  throw new TypeError(`${path} has no plugin`)
}

function isPlugin(value: unknown): value is Plugin {
  return typeof value === 'object' && value !== null && 'setup' in value && typeof value.setup === 'function'
}

export const call = <T,>(target: T, method: keyof T, ...args: unknown[]) =>
  (<any>target)[method](...args) //~
