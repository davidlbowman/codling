import { EMPTY, Subject, catchError, switchMap, throwError, timer } from 'rxjs';
import type { Observable } from 'rxjs';

export type Post = { id: number; title: string };
type Load = (page: number) => Observable<Post[]>;

export function feed(load: Load, every: number): Observable<Post[]> {
  return timer(0, every).pipe(
    switchMap((tick) => load(tick)),
    catchError((error: unknown) => {
      if (error instanceof DOMException) return EMPTY;
      return throwError(() => 'The feed is not available'); //~
    }),
  );
}

export class Uploads {
  private readonly progress = new Subject<number>();
  readonly progress$ = this.progress.asObservable();

  advance(percent: number): void {
    if (percent > 100) throw percent; //~
    this.progress.next(percent);
  }

  finish(): void {
    this.progress.complete();
  }
}
