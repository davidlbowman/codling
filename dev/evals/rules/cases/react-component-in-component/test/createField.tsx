import { createContext, useContext, useId, type ReactNode } from 'react'

export function createField<T>(name: string, parse: (raw: string) => T) {
  const Context = createContext<string | null>(null)

  function Root({ children }: { children: ReactNode }) {
    const id = useId()
    return <Context.Provider value={id}>{children}</Context.Provider>
  }

  const Input = ({ onValue }: { onValue(value: T): void }) => {
    const id = useContext(Context)
    return <input id={id ?? undefined} name={name} onChange={(e) => onValue(parse(e.target.value))} />
  }

  return { Root, Input }
}

export const Age = createField('age', Number)

export function AgeForm({ onAge }: { onAge(age: number): void }) {
  return (
    <Age.Root>
      <Age.Input onValue={onAge} />
    </Age.Root>
  )
}
