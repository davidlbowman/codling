type Fetch = typeof globalThis.fetch;

interface Options {
  base: string;
  fetch?: Fetch;
}

export interface Book {
  isbn: string;
  title: string;
}

export function libraryClient({ base, fetch: send = globalThis.fetch }: Options) { //?
  const call = async <T>(path: string, init?: RequestInit): Promise<T> => {
    const response = await send(new URL(path, base), init); //~
    if (!response.ok) throw new Error(`${path}: ${response.statusText}`);
    return (await response.json()) as T;
  };

  return {
    book: (isbn: string) => call<Book>(`/books/${isbn}`),
    lend: (isbn: string, reader: string) =>
      call<Book>(`/books/${isbn}/loans`, { method: 'POST', body: JSON.stringify({ reader }) }),
  };
}

export const covers = (books: Book[]) =>
  Promise.all(books.map(({ isbn }) => `https://covers.example.com/${isbn}.jpg`).map((url) => fetch(url))); //~
