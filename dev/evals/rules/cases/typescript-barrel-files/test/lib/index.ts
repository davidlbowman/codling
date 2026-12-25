import type { z } from 'zod';

export { z } from 'zod'; //~
export { clsx as cx } from 'clsx'; //~
export { //~
  addDays,
  differenceInCalendarDays,
  format as formatDate,
} from 'date-fns';

export type Shape<T extends z.ZodType> = z.infer<T>;

export type Result<T> =
  | { ok: true; value: T }
  | { ok: false; problems: string[] };

export function parse<T extends z.ZodType>(schema: T, input: unknown): Result<Shape<T>> {
  const parsed = schema.safeParse(input);
  return parsed.success
    ? { ok: true, value: parsed.data }
    : { ok: false, problems: parsed.error.issues.map((issue) => issue.message) };
}
