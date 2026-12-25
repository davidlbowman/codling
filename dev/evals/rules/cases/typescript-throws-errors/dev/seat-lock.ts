type Seat = { row: number; number: number };

const messages = {
  taken: 'Somebody else was faster',
  closed: 'The box office is closed',
};

function describe({ row, number }: Seat): string {
  return `row ${row}, seat ${number}`;
}

export class SeatLocks {
  private readonly holders = new Map<string, string>();

  lock(seat: Seat, customer: string): void {
    const key = describe(seat);
    const holder = this.holders.get(key);
    if (holder && holder !== customer) {
      const problem = { seat, holder, message: messages.taken };
      throw problem; //~
    }
    this.holders.set(key, customer);
  }

  release(seat: Seat, customer: string): void {
    const key = describe(seat);
    if (this.holders.get(key) !== customer) {
      throw describe(seat); //~
    }
    this.holders.delete(key);
  }

  close(): never {
    this.holders.clear();
    throw messages.closed; //~
  }
}
