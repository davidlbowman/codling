type Source = { random(): number };

interface Trace {
  id: string;
  parent?: string;
}

const id = (length: number) =>
  Array.from({ length }, () => ((Math['random']() * 16) | 0).toString(16)).join(''); //~

export class Sampler {
  constructor(private readonly share: number, private readonly source: Source = Math) {} //?

  keep(): boolean {
    return this.source.random() < this.share; //?
  }

  start(parent?: Trace): Trace | undefined {
    if (!parent && !this.keep()) return undefined;
    return { id: id(16), parent: parent?.id };
  }
}

export const newRequestId = (): string => self.crypto.randomUUID(); //~

export const header = ({ id, parent }: Trace) => `00-${parent ?? id}-${id}-01`;
