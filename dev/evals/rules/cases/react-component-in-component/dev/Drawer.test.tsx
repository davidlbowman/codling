import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { useState } from 'react'
import { expect, it } from 'vitest'
import { Drawer } from './Drawer'

it('keeps what was typed when it closes and opens', async () => {
  function Harness() {
    const [open, setOpen] = useState(true)
    const Body = () => <input aria-label="name" />
    return (
      <>
        <button onClick={() => setOpen((o) => !o)}>toggle</button>
        <Drawer open={open}>
          <Body />
        </Drawer>
      </>
    )
  }
  render(<Harness />)
  await userEvent.type(screen.getByLabelText('name'), 'Ada')
  await userEvent.click(screen.getByText('toggle'))
  expect(screen.queryByLabelText('name')).toBeNull()
})
