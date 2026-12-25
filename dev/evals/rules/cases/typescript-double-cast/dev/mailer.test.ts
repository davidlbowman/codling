import { expect, it, vi } from 'vitest'
import type { Transport } from './mailer'
import { Mailer } from './mailer'

const transport = { send: vi.fn() } as unknown as Transport

it('sends one mail for each address', async () => {
  const mailer = new Mailer(transport)
  await mailer.sendAll(['a@example.com', 'b@example.com'], 'Hello')
  expect(transport.send).toHaveBeenCalledTimes(2)
})

it('ignores a missing address', async () => {
  const mailer = new Mailer(transport)
  await mailer.sendAll([undefined as unknown as string], 'Hello')
  expect(transport.send).not.toHaveBeenCalledWith(undefined, 'Hello')
})
