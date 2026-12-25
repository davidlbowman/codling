import { from, tap, mergeMap, type Observable } from 'rxjs';

interface Feed {
  url: string;
  posts: string[];
}

type Print = (...values: unknown[]) => void;

const print: Print = console.log.bind(console, '[feeds]'); //?

export function importFeeds(urls: string[], load: (url: string) => Promise<Feed>): Observable<Feed> {
  print('loading', urls.length); //~
  return from(urls).pipe(
    mergeMap((url) => load(url), 4),
    tap({
      next: (feed) => print(feed.url, feed.posts.length), //~
      error: console.error, //~
    }),
  );
}

export const titles = (feeds: Feed[]) => feeds.flatMap((feed) => feed.posts).toSorted();
