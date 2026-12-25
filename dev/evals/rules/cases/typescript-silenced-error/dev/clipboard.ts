export async function copyImage(blob: Blob): Promise<boolean> {
  if (!('ClipboardItem' in window)) return false
  await navigator.clipboard.write([new ClipboardItem({ [blob.type]: blob })])
  return true
}

export function legacyCopy(text: string): void {
  const area = document.createElement('textarea')
  area.value = text
  document.body.append(area)
  area.select()
  // @ts-expect-error Old Safari wants a third argument that lib.dom does not know about.
  document.execCommand('copy', false, null, true)
  area.remove()
}

export function isTouch(): boolean {
  // @ts-expect-error: msMaxTouchPoints only exists in old Edge
  return navigator.maxTouchPoints > 0 || navigator.msMaxTouchPoints > 0
}
