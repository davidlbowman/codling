import got from 'got';
import ky from 'ky';

interface Photo {
  id: string;
  url: string;
}

const photos = got.extend({ //~
  prefixUrl: 'https://photos.example.com',
  retry: { limit: 2 },
});

export const search = (words: string[]) =>
  photos('search', { searchParams: { q: words.join(' ') } }).json<Photo[]>(); //~

export async function related(id: string): Promise<Photo[]> {
  return ky.get(`https://photos.example.com/${id}/related`).json<Photo[]>(); //~
}

export async function* pages(query: string): AsyncGenerator<Photo[]> {
  for (let page = 1; page < 10; page++) {
    const found = await photos.get('search', { searchParams: { q: query, page } }).json<Photo[]>(); //~
    if (found.length === 0) return;
    yield found;
  }
}
