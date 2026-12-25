export function debounce<F extends (...args: any[]) => void>(run: F, wait: number) { //?
  let timer: ReturnType<typeof setTimeout> | undefined
  return (...args: Parameters<F>) => {
    clearTimeout(timer)
    timer = setTimeout(() => run(...args), wait)
  }
}

export function memoize<K, V>(compute: (key: K) => V) {
  const known = new Map<K, V>()
  return (key: K): V => {
    if (!known.has(key)) known.set(key, compute(key))
    return known.get(key)!
  }
}

export async function guarded(run: () => Promise<void>, report: (text: string) => void) {
  try {
    await run()
  } catch (error: any) { //~
    report(error.message)
  }
}
