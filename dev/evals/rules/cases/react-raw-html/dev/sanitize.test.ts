import { beforeEach, expect, it } from 'vitest'
import { sanitize } from './sanitize'

let host: HTMLElement

beforeEach(() => {
  document.body.innerHTML = '<main id="host"></main>'
  host = document.getElementById('host')!
})

it.each(['<img src=x onerror=alert(1)>', '<svg onload=alert(1)>'])('takes the script out of %s', (dirty) => {
  host.innerHTML = sanitize(dirty)
  expect(host.innerHTML).not.toMatch(/alert/)
})

it('keeps bold text', () => {
  host.innerHTML = '<b>hi</b>'
  expect(sanitize(host.innerHTML)).toBe('<b>hi</b>')
})
