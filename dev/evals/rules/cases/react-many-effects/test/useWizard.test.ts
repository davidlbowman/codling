import { act, renderHook } from '@testing-library/react-hooks'
import { useEffect, useState } from 'react'
import { useWizard } from './useWizard'

describe('useWizard', () => {
  it('works when a parent mirrors its step', () => {
    const { result } = renderHook(() => {
      const wizard = useWizard(['name', 'plan', 'pay'])
      const [step, setStep] = useState(wizard.step)
      const [log, setLog] = useState<string[]>([])
      useEffect(() => setStep(wizard.step), [wizard.step])
      useEffect(() => setLog((l) => [...l, step]), [step])
      return { wizard, log }
    })
    act(() => result.current.wizard.next())
    expect(result.current.log).toEqual(['name', 'plan'])
  })
})
