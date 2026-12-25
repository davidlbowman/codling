import * as proc from 'node:process';

type Reader<T> = (fallback: T) => T;

function reader<T>(name: string, parse: (text: string) => T): Reader<T> {
  return (fallback) => {
    const text = proc.env[name]; //~
    return text === undefined ? fallback : parse(text);
  };
}

export const readNumber = (name: string) => reader(name, Number);
export const readList = (name: string) => reader(name, (text) => text.split(','));

export const names = (prefix: string) =>
  Object.keys(proc.env).filter((name) => name.startsWith(prefix)); //~

export function snapshot(): Record<string, string> {
  const { PATH, HOME, ...rest } = { ...proc.env }; //~
  return Object.fromEntries(
    Object.entries({ PATH, HOME }).concat(Object.entries(rest).slice(0, 10)),
  ) as Record<string, string>;
}
