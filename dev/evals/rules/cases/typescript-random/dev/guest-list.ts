import { nanoid } from 'nanoid';
import { v4 as uuid, v5, validate } from 'uuid';

const NAMESPACE = '1b671a64-40d5-491e-99b0-da01ff1f3341';

export interface Guest {
  id: string;
  email: string;
  code: string;
}

export function invite(email: string): Guest {
  return { id: uuid(), email, code: nanoid(8) }; //~
}

export const idFor = (email: string) => v5(email.toLowerCase(), NAMESPACE);

export function parseGuest(input: Partial<Guest>): Guest {
  const { id = '', email, code } = input;
  if (!validate(id) || !email) throw new Error('This is not a guest');
  return { id, email, code: code ?? nanoid() }; //~
}
