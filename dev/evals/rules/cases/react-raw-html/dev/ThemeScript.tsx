const SCRIPT = `
  try {
    var saved = localStorage.getItem('theme')
    if (saved === 'dark') document.documentElement.classList.add('dark')
  } catch (e) {}
`

export function ThemeScript() {
  return <script dangerouslySetInnerHTML={{ __html: SCRIPT }} />
}

export function Document({ children, lang }: { children: React.ReactNode; lang: string }) {
  return (
    <html lang={lang}>
      <head>
        <ThemeScript />
      </head>
      <body>{children}</body>
    </html>
  )
}
