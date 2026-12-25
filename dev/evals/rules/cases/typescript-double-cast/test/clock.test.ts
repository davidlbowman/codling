import { jest } from '@jest/globals'
import { schedule } from './schedule'
import type { Clock } from './clock'

describe('schedule', () => {
  const clock = { now: () => 0, sleep: jest.fn() } as unknown as jest.Mocked<Clock>

  it('sleeps until the next full hour', async () => {
    clock.now = jest.fn(() => 1_800_000) as any as typeof clock.now
    await schedule(clock, () => undefined)
    expect(clock.sleep).toHaveBeenCalledWith(1_800_000)
  })

  it('does not sleep on the hour', async () => {
    clock.now = jest.fn(() => 3_600_000) as any as typeof clock.now
    await schedule(clock, () => undefined)
    expect(clock.sleep).toHaveBeenLastCalledWith(0)
  })
})
