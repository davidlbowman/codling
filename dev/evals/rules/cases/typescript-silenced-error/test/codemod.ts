import { Project, SyntaxKind } from 'ts-morph'

const BANNER = '// @ts-nocheck'

export function removeBanners(project: Project): number {
  let removed = 0
  for (const file of project.getSourceFiles()) {
    const text = file.getFullText()
    if (!text.startsWith(BANNER)) continue
    file.replaceWithText(text.slice(BANNER.length).trimStart())
    removed++
  }
  return removed
}

export function countCasts(project: Project): number {
  const template = `
    // @ts-ignore
    const example = 1
  `
  const files = project.getSourceFiles().filter((file) => file.getFullText() !== template)
  return files.flatMap((file) => file.getDescendantsOfKind(SyntaxKind.AsExpression)).length
}
