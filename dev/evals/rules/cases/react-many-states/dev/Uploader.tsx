import { useReducer, useState } from 'react'
import { upload } from './upload'

type State = { phase: 'idle' | 'sending' | 'done' | 'failed'; percent: number; message?: string }
type Action = { type: 'progress'; percent: number } | { type: 'done' } | { type: 'failed'; message: string }

// Was useState for sending, percent, done and message.
function reducer(state: State, action: Action): State {
  if (action.type === 'progress') return { phase: 'sending', percent: action.percent }
  if (action.type === 'done') return { phase: 'done', percent: 100 }
  return { ...state, phase: 'failed', message: action.message }
}

export function Uploader() {
  const [state, dispatch] = useReducer(reducer, { phase: 'idle', percent: 0 })
  const [hover, setHover] = useState(false)

  const drop = (file: File) =>
    upload(file, (percent) => dispatch({ type: 'progress', percent })).then(
      () => dispatch({ type: 'done' }),
      (error) => dispatch({ type: 'failed', message: String(error) }),
    )

  return (
    <label data-hover={hover} onDragEnter={() => setHover(true)} onDragLeave={() => setHover(false)}>
      <input type="file" onChange={(e) => e.target.files && drop(e.target.files[0])} />
      {state.phase} {state.percent}% {state.message}
    </label>
  )
}
