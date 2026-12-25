import dayjs from 'dayjs';
import utc from 'dayjs/plugin/utc';
import { isPast, parseISO, addMonths } from 'date-fns';

dayjs.extend(utc);

export interface Membership {
  startedOn: string;
  months: number;
}

export const endOf = ({ startedOn, months }: Membership) => addMonths(parseISO(startedOn), months);

export function isExpired(membership: Membership): boolean {
  return isPast(endOf(membership)); //~
}

export function daysUsed(membership: Membership): number {
  return dayjs().diff(dayjs(membership.startedOn), 'day'); //~
}

export function renew(membership: Membership): Membership {
  const startedOn = dayjs.utc().startOf('day').format('YYYY-MM-DD'); //~
  return { ...membership, startedOn };
}

export const label = ({ startedOn }: Membership) => dayjs(startedOn).format('D MMMM YYYY');
