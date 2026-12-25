import { useEffect, useRef } from 'react'

type Mail = { subject: string; bodyHtml: string }

export function MailPreview({ mail, print }: { mail: Mail; print: boolean }) {
  const frame = useRef<HTMLIFrameElement>(null)

  useEffect(() => {
    if (!print) return
    const popup = window.open('', '_blank')
    popup?.document.write(mail.bodyHtml) //~
    popup?.print()
  }, [print, mail])

  return (
    <div>
      <h2>{mail.subject}</h2>
      <iframe
        ref={frame}
        title={mail.subject}
        srcDoc={mail.bodyHtml} //~
      />
      <iframe title="Text only" sandbox="" srcDoc={mail.bodyHtml} />
    </div>
  )
}
