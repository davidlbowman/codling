import * as React from 'react'
import { lint, type Problem } from './lint'

export function Editor({ initial, onSave }: { initial: string; onSave(text: string): void }) {
  const [text, setText] = React.useState(initial)
  const [problems, setProblems] = React.useState<Problem[]>([])
  const [canSave, setCanSave] = React.useState(false)

  React.useEffect(() => {
    let live = true
    lint(text).then((found) => {
      if (live) setProblems(found)
    })
    return () => {
      live = false
    }
  }, [text])

  React.useEffect(() => { //~
    setCanSave(problems.every((problem) => problem.level !== 'error'))
  }, [problems])

  React.useEffect(() => {
    const warn = (event: BeforeUnloadEvent) => event.preventDefault()
    window.addEventListener('beforeunload', warn)
    return () => window.removeEventListener('beforeunload', warn)
  }, [])

  return (
    <>
      <textarea value={text} onChange={(e) => setText(e.target.value)} />
      <button disabled={!canSave} onClick={() => onSave(text)}>
        Save
      </button>
    </>
  )
}
