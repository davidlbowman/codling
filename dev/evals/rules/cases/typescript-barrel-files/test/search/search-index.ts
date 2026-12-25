import { tokenize } from './tokenize';

export { stem } from './stem';
export type { Token } from './tokenize';

type Postings = Map<string, Set<number>>;

export class SearchIndex {
  private readonly postings: Postings = new Map();

  add(id: number, text: string): void {
    for (const token of tokenize(text)) {
      const ids = this.postings.get(token.stem) ?? new Set();
      ids.add(id);
      this.postings.set(token.stem, ids);
    }
  }

  find(query: string): number[] {
    const sets = tokenize(query).map((token) => this.postings.get(token.stem) ?? new Set<number>());
    const [first, ...rest] = sets;
    if (!first) return [];
    return [...first].filter((id) => rest.every((ids) => ids.has(id)));
  }
}
