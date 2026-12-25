import Chance from 'chance';
import { randomBytes as bytes, webcrypto } from 'node:crypto';

export interface Person {
  id: string;
  name: string;
  age: number;
}

const chance = new Chance(); //?
const stable = new Chance('demo');

export const demoPerson = (id: string): Person => ({ id, name: stable.name(), age: stable.age() });

export function randomPerson(): Person {
  return {
    id: webcrypto.randomUUID(), //~
    name: chance.name(), //~
    age: chance.integer({ min: 18, max: 90 }), //~
  };
}

export function anonymize(person: Person): Person {
  const name = bytes(4).toString('hex'); //~
  return { ...person, name };
}

export const byAge = (people: Person[]) => people.toSorted((a, b) => a.age - b.age);
