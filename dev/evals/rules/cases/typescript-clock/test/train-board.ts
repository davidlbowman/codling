import { DateTime, Duration } from 'luxon';

export interface Departure {
  line: string;
  destination: string;
  planned: string;
  delayMinutes: number;
}

const expected = ({ planned, delayMinutes }: Departure) =>
  DateTime.fromISO(planned).plus(Duration.fromObject({ minutes: delayMinutes }));

export function upcoming(departures: Departure[], zone: string): Departure[] {
  const now = DateTime.now().setZone(zone); //~
  return departures
    .filter((departure) => expected(departure) > now)
    .sort((a, b) => expected(a).toMillis() - expected(b).toMillis());
}

export function row(departure: Departure): string {
  const minutes = Math.ceil(expected(departure).diffNow('minutes').minutes); //~
  const when = minutes < 1 ? 'now' : `${minutes} min`;
  return `${departure.line.padEnd(4)} ${departure.destination.padEnd(20)} ${when}`;
}

export const clockFace = () => DateTime.local().toFormat('HH:mm'); //~

export const newYear = (year: number) => DateTime.local(year, 1, 1);
