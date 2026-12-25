import { useEffect, useState } from 'react'

export function ExportButton({ reportId }: { reportId: string }) {
  const [url, setUrl] = useState<string>()
  const [busy, setBusy] = useState(false)

  async function start() {
    setBusy(true)
    try {
      const response = await fetch(`/api/reports/${reportId}/export`, { method: 'POST' })
      setUrl(URL.createObjectURL(await response.blob()))
    } finally {
      setBusy(false)
    }
  }

  useEffect(() => {
    if (!url) return
    return () => URL.revokeObjectURL(url)
  }, [url])

  if (url) {
    return (
      <a href={url} download>
        Save the file
      </a>
    )
  }
  return (
    <button disabled={busy} onClick={start}>
      Export
    </button>
  )
}
