import { DateTime, Interval } from 'luxon';
import { differenceInMinutes, isBefore, isSameDay, max } from 'date-fns';

export interface Match {
  court: number;
  starts: Date;
  ends: Date;
}

export const length = (match: Match) => differenceInMinutes(match.ends, match.starts);

export function overlaps(a: Match, b: Match): boolean {
  const span = (match: Match) => Interval.fromDateTimes(match.starts, match.ends);
  return a.court === b.court && span(a).overlaps(span(b));
}

export function running(matches: Match[], now: Date): Match[] {
  return matches.filter((match) => isBefore(match.starts, now) && isBefore(now, match.ends));
}

export function lastOf(matches: Match[], day: Date): Date {
  return max(matches.filter((match) => isSameDay(match.starts, day)).map((match) => match.ends));
}

export const poster = (match: Match) =>
  `Court ${match.court}, ${DateTime.fromJSDate(match.starts).toFormat('cccc HH:mm')}`;
