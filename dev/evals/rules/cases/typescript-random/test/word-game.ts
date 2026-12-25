import { randomUUID } from './fake-ids';

export interface Random {
  int(below: number): number;
}

export interface Tile {
  id: string;
  letter: string;
}

const bag = 'EEEEEEAAAAIIIIOOOONNNRRRTTTLLSSUUDDG';

export function drawTiles(random: Random, count: number): Tile[] {
  const left = [...bag];
  return Array.from({ length: count }, () => {
    const [letter = ''] = left.splice(random.int(left.length), 1);
    return { id: randomUUID(), letter };
  });
}

export const isWord = (words: ReadonlySet<string>, tiles: Tile[]) =>
  words.has(tiles.map((tile) => tile.letter).join('').toLowerCase());

export const tip = 'Random letters? Math.random is not involved, the host decides.';
