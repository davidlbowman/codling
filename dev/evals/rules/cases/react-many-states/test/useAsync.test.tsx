import { renderHook, waitFor } from '@testing-library/react'
import { useState } from 'react'
import { useAsync } from './useAsync'

function useOldAsync<T>(run: () => Promise<T>) {
  const [value, setValue] = useState<T>()
  const [pending, setPending] = useState(false)
  const start = async () => {
    setPending(true)
    setValue(await run())
    setPending(false)
  }
  return { value, pending, start }
}

test.each([useAsync, useOldAsync])('%o gives the value', async (useIt) => {
  const { result } = renderHook(() => useIt(() => Promise.resolve(7)))
  await result.current.start()
  await waitFor(() => expect(result.current.value).toBe(7))
})
