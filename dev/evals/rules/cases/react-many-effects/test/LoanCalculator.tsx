import { useEffect, useReducer } from 'react'

type State = { amount: number; years: number; rate: number; monthly: number; warning: string }

const merge = (state: State, change: Partial<State>): State => ({ ...state, ...change })

export function LoanCalculator({ income }: { income: number }) {
  const [state, patch] = useReducer(merge, { amount: 200_000, years: 20, rate: 0, monthly: 0, warning: '' })

  useEffect(() => {
    patch({ rate: state.years > 15 ? 0.041 : 0.036 })
  }, [state.years])

  useEffect(() => { //~
    const r = state.rate / 12
    patch({ monthly: r ? (state.amount * r) / (1 - (1 + r) ** (-12 * state.years)) : 0 })
  }, [state.amount, state.rate, state.years])

  useEffect(() => { //~
    patch({ warning: state.monthly > income / 3 ? 'This may be too much' : '' })
  }, [state.monthly, income])

  return (
    <form>
      <input type="number" value={state.amount} onChange={(e) => patch({ amount: +e.target.value })} />
      <input type="number" value={state.years} onChange={(e) => patch({ years: +e.target.value })} />
      <strong>{state.monthly.toFixed(2)}</strong>
      <em>{state.warning}</em>
    </form>
  )
}
