import { expose, wrap, type Remote } from 'comlink'

export type Resizer = { resize(image: ArrayBuffer, width: number): Promise<ArrayBuffer> }

const as = <T>(value: unknown) => value as T //~

export function connect(url: URL): Remote<Resizer> {
  return wrap<Resizer>(new Worker(url, { type: 'module' }))
}

export function serve(resizer: Resizer) {
  expose(resizer)
}

export function fallback(script: { default: object }): Resizer {
  return as<Resizer>(script.default)
}

export function widthOf(message: MessageEvent<{ width: number }>): number {
  return Math.min(message.data.width, 4096)
}
