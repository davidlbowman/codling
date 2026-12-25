type Palette = { primary: string; surface: string; text: string }

const isHex = (color: string) => /^#[0-9a-f]{6}$/i.test(color)

export function applyPalette(palette: Partial<Palette>): void {
  for (const [name, color] of Object.entries(palette)) {
    if (isHex(color)) document.documentElement.style.setProperty(`--${name}`, color)
  }
}

export function readPalette(style: CSSStyleDeclaration): Palette {
  const read = (name: keyof Palette) => style.getPropertyValue(`--${name}`).trim()
  // eslint-disable-next-line no-console
  if (!read('primary')) console.warn('No palette. Ignore this in storybook, expect an error elsewhere.')
  return { primary: read('primary'), surface: read('surface'), text: read('text') }
}
