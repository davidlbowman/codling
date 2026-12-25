import { DatabaseSync, type StatementSync } from 'node:sqlite';

type Reading = { device: string; celsius: number };

class Readings extends DatabaseSync {
  private insert?: StatementSync;

  add({ device, celsius }: Reading): void {
    this.insert ??= this.prepare('insert into readings values (?, ?)'); //~
    this.insert.run(device, celsius); //~
  }

  average(device: string): number | undefined {
    const row = this.prepare('select avg(celsius) as average from readings where device = ?').get(device); //~
    return typeof row?.average === 'number' ? row.average : undefined;
  }
}

export function openReadings(): Readings {
  const readings = new Readings(':memory:'); //~
  readings.exec('create table readings (device text, celsius real) strict'); //~
  return readings;
}

export const toFahrenheit = (celsius: number) => celsius * 1.8 + 32;
