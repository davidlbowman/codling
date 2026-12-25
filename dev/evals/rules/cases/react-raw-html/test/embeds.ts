export type Embed = { id: string; markup: string }

function toFragment(markup: string): DocumentFragment {
  return document.createRange().createContextualFragment(markup) //~
}

export function placeEmbeds(embeds: Embed[]) {
  for (const { id, markup } of embeds) {
    document.getElementById(id)?.replaceChildren(toFragment(markup))
  }
}

export function swapHeader(header: Element, served: string) {
  const property = 'outerHTML' as const
  header[property] = served //~
}

export function readTitle(markup: string): string {
  const parsed = new DOMParser().parseFromString(markup, 'text/html')
  return parsed.querySelector('title')?.textContent ?? ''
}
