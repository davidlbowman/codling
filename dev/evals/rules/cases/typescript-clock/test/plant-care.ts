import moment, { type Moment } from 'moment';
import { formatDistanceToNow, isToday, subDays } from 'date-fns';

export interface Plant {
  name: string;
  watered: Date;
  every: number;
}

export function status(plant: Plant): string {
  if (isToday(plant.watered)) return 'fine'; //~
  return `watered ${formatDistanceToNow(plant.watered, { addSuffix: true })}`; //~
}

export function nextWatering(plant: Plant): Moment {
  return moment(plant.watered).add(plant.every, 'days');
}

export function thirsty(plants: Plant[]): Plant[] {
  const today = moment().endOf('day'); //~
  return plants.filter((plant) => nextWatering(plant).isBefore(today));
}

export const wateredBefore = (plant: Plant, day: Date, days: number) =>
  plant.watered < subDays(day, days);
