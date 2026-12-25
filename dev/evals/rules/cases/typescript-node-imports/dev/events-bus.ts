import { EventEmitter, once } from "events"; //~
import type { Readable } from "stream"; //~
import type { AddressInfo } from "node:net";

type Events = {
  listening: [AddressInfo];
  order: [{ id: string; total: number }];
  export: [Readable];
};

export class Bus extends EventEmitter<Events> {
  announce(id: string, total: number) {
    return this.emit("order", { id, total });
  }

  async nextExport(signal?: AbortSignal): Promise<Readable> {
    const [stream] = await once(this, "export", { signal });
    return stream as Readable;
  }
}

export const bus = new Bus();
