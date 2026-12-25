import { render, screen } from '@testing-library/react'
import { useEffect, useState } from 'react'
import { expect, it, vi } from 'vitest'
import { server } from '../testing/server'

function Probe({ url }: { url: string }) {
  const [text, setText] = useState('')
  useEffect(() => {
    fetch(url)
      .then((r) => r.text())
      .then(setText)
  }, [url])
  return <output>{text}</output>
}

it('serves the comments we recorded', async () => {
  const seen = vi.fn()
  server.events.on('request:start', seen)
  render(<Probe url="/api/comments" />)
  expect(await screen.findByText(/first!/)).toBeTruthy()
  expect(seen).toHaveBeenCalledOnce()
})
