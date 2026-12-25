import { render } from '@testing-library/react'
import { useEffect, useState } from 'react'
import { expect, test } from 'vitest'
import { countRenders } from '../testing/countRenders'

test('three effects in a row cost three more renders', () => {
  const counter = countRenders()
  function Chain() {
    const [a, setA] = useState(0)
    const [b, setB] = useState(0)
    const [c, setC] = useState(0)
    useEffect(() => setA(1), [])
    useEffect(() => setB(a), [a])
    useEffect(() => setC(b), [b])
    counter.hit()
    return <i>{c}</i>
  }
  render(<Chain />)
  expect(counter.total).toBe(4)
})
