import { useEffect as onChange, useReducer } from 'react'
import ky from 'ky'

type State = { rate?: number; error?: string }
type Action = { type: 'loaded'; rate: number } | { type: 'failed'; error: string }

function reduce(_: State, action: Action): State {
  return action.type === 'loaded' ? { rate: action.rate } : { error: action.error }
}

const rates = ky.create({ prefixUrl: 'https://rates.example.com', retry: 2 })

export function useExchangeRate(from: string, to: string): State {
  const [state, dispatch] = useReducer(reduce, {})

  onChange(() => { //~
    let stale = false
    ;(async () => {
      try {
        const { rate } = await rates.get(`${from}/${to}`).json<{ rate: number }>()
        if (!stale) dispatch({ type: 'loaded', rate })
      } catch (error) {
        if (!stale) dispatch({ type: 'failed', error: String(error) })
      }
    })()
    return () => {
      stale = true
    }
  }, [from, to])

  return state
}
