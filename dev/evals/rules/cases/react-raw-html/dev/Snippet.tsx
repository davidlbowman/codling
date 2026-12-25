import { useRef, useState } from 'react'

const EXAMPLE = '<div dangerouslySetInnerHTML={{ __html: post.body }} />'

export function Snippet({ caption }: { caption: string }) {
  const code = useRef<HTMLPreElement>(null)
  const [copied, setCopied] = useState(false)

  async function copy() {
    const html = code.current?.innerHTML ?? ''
    await navigator.clipboard.writeText(html.replaceAll('&lt;', '<').replaceAll('&gt;', '>'))
    setCopied(true)
  }

  return (
    <figure>
      <pre ref={code}>{EXAMPLE}</pre>
      <figcaption>{caption}</figcaption>
      <button onClick={copy}>{copied ? 'Copied' : 'Copy'}</button>
    </figure>
  )
}
