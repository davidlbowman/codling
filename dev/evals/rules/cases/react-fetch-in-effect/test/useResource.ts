// in home
import { useEffect, useState } from 'react'

type Resource<T> = { value?: T; error?: unknown; loading: boolean }

const cache = new Map<string, unknown>()

export function useResource<T>(url: string, read: (body: unknown) => T): Resource<T> {
  const [resource, setResource] = useState<Resource<T>>({ loading: true })

  useEffect(() => { //?
    const abort = new AbortController()
    if (cache.has(url)) {
      setResource({ value: read(cache.get(url)), loading: false })
      return
    }
    fetch(url, { signal: abort.signal })
      .then((response) => response.json())
      .then((body) => {
        cache.set(url, body)
        setResource({ value: read(body), loading: false })
      })
      .catch((error) => abort.signal.aborted || setResource({ error, loading: false }))
    return () => abort.abort()
  }, [url])

  return resource
}
