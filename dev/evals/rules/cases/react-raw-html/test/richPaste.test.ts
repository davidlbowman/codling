import { fireEvent } from '@testing-library/dom'
import { attachPaste } from './richPaste'

describe('attachPaste', () => {
  const field = document.createElement('div')

  it('drops scripts that come with the paste', () => {
    field.innerHTML = '<p>before</p>'
    attachPaste(field)
    fireEvent.paste(field, {
      clipboardData: { getData: () => '<script>window.hacked = true</script><b>after</b>' },
    })
    expect(field.innerHTML).toBe('<p>before</p><b>after</b>')
    expect('hacked' in window).toBe(false)
  })
})
