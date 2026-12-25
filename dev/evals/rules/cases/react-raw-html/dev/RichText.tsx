import { marked } from 'marked'
import { createElement, type HTMLAttributes } from 'react'

const markup = (source: string): HTMLAttributes<HTMLElement> => ({
  dangerouslySetInnerHTML: { __html: marked.parse(source) as string }, //~
})

type Props = { source: string; inline?: boolean }

export function RichText({ source, inline }: Props) {
  return inline ? <span {...markup(source)} /> : <div {...markup(source)} />
}

export function Headline({ text, level }: { text: string; level: 1 | 2 | 3 }) {
  const highlighted = { __html: text.replace(/\*(.+?)\*/g, '<mark>$1</mark>') }
  return createElement(`h${level}`, { className: 'headline', dangerouslySetInnerHTML: highlighted }) //~
}
