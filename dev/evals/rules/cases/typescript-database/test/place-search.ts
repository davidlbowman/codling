import { URLSearchParams } from 'node:url';

export interface Place {
  id: string;
  name: string;
  tags: string[];
}

export interface Places {
  find(filter: Partial<Place>): Promise<Place[]>;
  save(place: Place): Promise<void>;
}

export async function search(places: Places, address: URL): Promise<Place[]> {
  const query = new URLSearchParams(address.search);
  const found = await places.find({ name: query.get('name') ?? undefined });
  const tag = query.get('tag');
  return tag === null ? found : found.filter((place) => place.tags.includes(tag));
}

export class MemoryPlaces implements Places {
  private readonly rows = new Map<string, Place>();

  async find({ name }: Partial<Place>): Promise<Place[]> {
    return [...this.rows.values()].filter((row) => name === undefined || row.name === name);
  }

  async save(place: Place): Promise<void> {
    this.rows.set(place.id, place);
  }
}

export const nearest = (root: Element) => root.querySelector('[data-place]');
