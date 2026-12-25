import { type Observable, map, mergeMap, of, throwError } from 'rxjs';

export interface Comment {
  id: string;
  author: string;
  text: string;
}

export type Verdict = { comment: Comment; rejected: boolean; reason?: string };

export class Moderation {
  constructor(private readonly blocked: ReadonlySet<string>) {}

  reject(comment: Comment, reason: string): Verdict {
    return { comment, rejected: true, reason };
  }

  judge(comment: Comment): Verdict {
    if (this.blocked.has(comment.author)) return this.reject(comment, 'blocked');
    if (comment.text.length === 0) return this.reject(comment, 'empty');
    return { comment, rejected: false };
  }

  watch(comments: Observable<Comment>): Observable<Verdict> {
    return comments.pipe(
      mergeMap((comment) =>
        comment.id === ''
          ? throwError(() => new TypeError('A comment without an id'))
          : of(comment),
      ),
      map((comment) => this.judge(comment)),
    );
  }
}
