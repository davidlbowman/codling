type Circle = { kind: 'circle'; radius: number }
type Square = { kind: 'square'; side: number }
type Shape = Circle | Square

export function area(shape: Shape): number {
  switch (shape.kind) {
    case 'circle':
      return Math.PI * shape.radius ** 2
    case 'square':
      return shape.side ** 2
  }
}

export function parseShape(text: string): Shape {
  const value: unknown = JSON.parse(text)
  if (typeof value === 'object' && value !== null && 'kind' in value) {
    if (value.kind === 'circle' && 'radius' in value && typeof value.radius === 'number') {
      return { kind: 'circle', radius: value.radius }
    }
    if (value.kind === 'square' && 'side' in value && typeof value.side === 'number') {
      return { kind: 'square', side: value.side }
    }
  }
  throw new Error('unknown shape')
}
