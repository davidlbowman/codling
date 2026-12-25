// @ts-check
type Callback = (visible: boolean) => void

const callbacks = new WeakMap<Element, Callback>()

const observer = new IntersectionObserver((entries) => {
  for (const entry of entries) callbacks.get(entry.target)?.(entry.isIntersecting)
})

export function onVisible(element: Element, callback: Callback): () => void {
  callbacks.set(element, callback)
  observer.observe(element)
  return () => observer.unobserve(element)
}

export function supportsV2(): boolean {
  // @ts-expect-error -- trackVisibility is only in Chrome, remove this when lib.dom has it
  return new IntersectionObserver(() => {}, { trackVisibility: true, delay: 100 }).trackVisibility === true
}
