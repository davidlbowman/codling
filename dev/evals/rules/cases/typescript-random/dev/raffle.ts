import { randomInt, randomUUID } from 'node:crypto';

export interface Ticket {
  id: string;
  owner: string;
}

export function sell(owner: string, count: number): Ticket[] {
  return Array.from({ length: count }, () => ({ id: randomUUID(), owner })); //~
}

export function draw(tickets: Ticket[], prizes: number): Ticket[] {
  const left = [...tickets];
  const winners: Ticket[] = [];
  while (winners.length < prizes && left.length > 0) {
    const [winner] = left.splice(randomInt(left.length), 1); //~
    if (winner) winners.push(winner);
  }
  return winners;
}

export const color = () => `hsl(${Math.floor(Math.random() * 360)} 70% 50%)`; //~
