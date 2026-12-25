import DOMPurify from 'dompurify'
import { marked } from 'marked'
import { useMemo } from 'react'

type Props = { title: string; markdown: string }

export function HelpArticle({ title, markdown }: Props) {
  const clean = useMemo(() => DOMPurify.sanitize(marked.parse(markdown, { async: false })), [markdown])
  return (
    <article>
      <h1>{title}</h1>
      <div dangerouslySetInnerHTML={{ __html: clean }} />
      <footer>
        <a href="/help">All articles</a>
      </footer>
    </article>
  )
}
