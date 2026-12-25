import parse from 'html-react-parser'
import sanitizeHtml from 'sanitize-html'

type Props = { html: string; footer: string; icon: string }

const allowed = { allowedTags: ['b', 'i', 'a'], allowedAttributes: { a: ['href'] } }

export function Announcement({ html, footer, icon }: Props) {
  return (
    <aside>
      <i className={icon} />
      <div dangerouslySetInnerHTML={{ __html: sanitizeHtml(html, allowed) }} />
      <small>{parse(sanitizeHtml(footer, allowed))}</small>
    </aside>
  )
}

export function Banner({ html }: Pick<Props, 'html'>) {
  return <div role="banner">{parse(html)}</div> //?
}
