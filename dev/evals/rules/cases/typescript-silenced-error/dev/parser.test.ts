import { describe, expect, it } from 'vitest'
import { parseAmount } from './parser'

describe('parseAmount', () => {
  it('reads cents', () => {
    expect(parseAmount('12.34')).toBe(1234)
  })

  it('throws for things that are not text', () => {
    // @ts-expect-error
    expect(() => parseAmount(12)).toThrow(TypeError)
    // @ts-ignore
    expect(() => parseAmount(null)).toThrow(TypeError)
  })
})
