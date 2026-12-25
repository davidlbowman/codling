export { pipeline } from 'stream/promises' //~
export * from 'node:zlib'
export { setTimeout as sleep } from 'timers/promises' //~
export type { ReadableStream as WebStream } from 'stream/web' //~

import { Transform, type TransformCallback } from 'node:stream'

export function lines(): Transform {
  let rest = ''
  return new Transform({
    readableObjectMode: true,
    transform(chunk: Buffer, _encoding, done: TransformCallback) {
      const parts = (rest + chunk.toString('utf8')).split('\n')
      rest = parts.pop() ?? ''
      for (const part of parts) this.push(part)
      done()
    },
    flush(done) {
      if (rest) this.push(rest)
      done()
    },
  })
}
