import Markdown from 'react-markdown'
import { Link } from 'react-router-dom'
import { CodeBlock } from './CodeBlock'

interface Props {
  version: string
  body: string
  onAnchor(id: string): void
}

export default function ReleaseNotes({ version, body, onAnchor }: Props) {
  return (
    <article>
      <h1>What changed in {version}</h1>
      <Markdown
        components={{
          code: CodeBlock,
          a: ({ href, children }) => <Link to={href ?? '#'}>{children}</Link>, //~
          h2({ children, id }) { //~
            return <h2 onClick={() => id && onAnchor(id)}>{children}</h2>
          },
        }}
      >
        {body}
      </Markdown>
    </article>
  )
}
