import { expectTypeOf } from 'expect-type'
import { createClient } from './client'

type Api = { '/users': { id: string }[]; '/health': 'ok' }

test('knows the paths', () => {
  const client = createClient<Api>('http://localhost')
  expectTypeOf(client.get('/health')).resolves.toEqualTypeOf<'ok'>()
  // @ts-expect-error
  client.get('/nothing')
})

test('refuses a number as address', () => {
  // @ts-ignore
  expect(() => createClient(8080)).toThrow()
})
