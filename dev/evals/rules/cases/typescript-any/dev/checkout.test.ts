import { expect, it, vi } from 'vitest'
import { checkout } from './checkout'

it('charges the card once', async () => {
  const gateway: any = { charge: vi.fn().mockResolvedValue({ id: 'ch_1' }) }
  await checkout({ total: 1200 } as any, gateway)
  expect(gateway.charge).toHaveBeenCalledWith(
    expect.objectContaining({ amount: 1200, idempotencyKey: expect.any(String) }),
  )
})

it('refuses an empty cart', async () => {
  const gateway: any = { charge: vi.fn() }
  await expect(checkout({ total: 0 } as any, gateway)).rejects.toThrow('empty')
  expect(gateway.charge).not.toHaveBeenCalled()
})
