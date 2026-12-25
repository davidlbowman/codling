export type Finding = { line: number; rule: string }

const MARKERS = ['@ts-ignore', '@ts-nocheck', '@ts-expect-error']

/**
 * Finds comments such as `@ts-ignore` in the files of a customer.
 * We never write one of these ourselves.
 */
export function findMarkers(source: string): Finding[] {
  return source.split('\n').flatMap((text, index) => {
    const rule = MARKERS.find((marker) => text.includes(`// ${marker}`))
    return rule ? [{ line: index + 1, rule }] : []
  })
}

export function explain(finding: Finding): string {
  const url = 'https://docs.example.com/rules#' + finding.rule.slice(1)
  return `Line ${finding.line} uses // @ts-ignore or something like it, see ${url}`
}
