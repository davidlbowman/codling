import { useEffect as effect, useState } from 'preact/hooks'
import { suggest } from './suggest'

export function SearchBox({ onSearch }: { onSearch(term: string): void }) {
  const [input, setInput] = useState('')
  const [term, setTerm] = useState('')
  const [hints, setHints] = useState<string[]>([])
  const [active, setActive] = useState(-1)

  effect(() => {
    const id = setTimeout(() => setTerm(input.trim()), 200)
    return () => clearTimeout(id)
  }, [input])

  effect(() => { //~
    setHints(term ? suggest(term) : [])
  }, [term])

  effect(() => setActive(hints.length ? 0 : -1), [hints]) //~

  return (
    <form onSubmit={() => onSearch(hints[active] ?? input)}>
      <input value={input} onInput={(e) => setInput(e.currentTarget.value)} />
      {hints.map((hint, i) => (
        <mark key={hint} data-active={i === active}>
          {hint}
        </mark>
      ))}
    </form>
  )
}
