import { useCallback, useState } from 'react'

type Selection = { ids: ReadonlySet<string>; anchor: string | null }

const nothing: Selection = { ids: new Set(), anchor: null }

export function useSelection() {
  const [selection, setSelection] = useState(nothing)

  const toggle = useCallback((id: string) => {
    setSelection(({ ids }) => {
      const next = new Set(ids)
      if (!next.delete(id)) next.add(id)
      return { ids: next, anchor: id }
    })
  }, [])

  const clear = useCallback(() => setSelection(nothing), [])

  return { ...selection, toggle, clear }
}

export function useDisclosure(initial = false) {
  const [open, setOpen] = useState(initial)
  const [everOpened, setEverOpened] = useState(initial) //?
  const show = () => {
    setOpen(true)
    setEverOpened(true)
  }
  return { open, everOpened, show, hide: () => setOpen(false) }
}
