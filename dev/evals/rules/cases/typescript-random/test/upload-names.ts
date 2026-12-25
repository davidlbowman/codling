import { customAlphabet, urlAlphabet } from 'nanoid';
import * as uuid from 'uuid';
import { ObjectId } from 'mongodb';

const short = customAlphabet('23456789abcdefghjkmnpqrstuvwxyz', 10); //?

export function uploadName(file: string): string {
  const extension = file.split('.').at(-1) ?? 'bin';
  return `${short()}.${extension}`; //~
}

export const batchId = () => uuid.v7(); //~

export const documentId = () => new ObjectId().toHexString(); //~

export const parseDocumentId = (text: string) => new ObjectId(text);

export function isSafe(name: string): boolean {
  return [...name].every((letter) => letter === '.' || urlAlphabet.includes(letter));
}

export const version = (id: string) => (uuid.validate(id) ? uuid.version(id) : undefined);
