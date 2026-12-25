import { act, render, screen } from '@testing-library/react'
import { useState } from 'react'
import { expect, it } from 'vitest'

it('renders once when three setters run in one click', () => {
  let renders = 0
  function Probe() {
    const [data, setData] = useState('')
    const [loading, setLoading] = useState(true)
    const [error, setError] = useState<string>()
    renders++
    const finish = () => {
      setData('ok')
      setLoading(false)
      setError(undefined)
    }
    return <button onClick={finish}>{loading ? 'wait' : (error ?? data)}</button>
  }
  render(<Probe />)
  act(() => screen.getByRole('button').click())
  expect(renders).toBe(2)
})
