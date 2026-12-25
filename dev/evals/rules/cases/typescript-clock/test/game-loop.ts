type Step = (seconds: number) => void;

export function startLoop(step: Step): () => void {
  let previous = globalThis.performance.now(); //~
  let frame = requestAnimationFrame(function tick(time) {
    step(Math.min((time - previous) / 1000, 0.1));
    previous = time;
    frame = requestAnimationFrame(tick);
  });
  return () => cancelAnimationFrame(frame);
}

export class Combo {
  private last = 0;
  count = 0;

  hit(event: PointerEvent): number {
    this.count = event.timeStamp - this.last < 400 ? this.count + 1 : 1;
    this.last = event.timeStamp;
    return this.count;
  }
}

export class Cooldown {
  private readyAt = 0;

  constructor(private readonly ms: number, private readonly clock: DateConstructor = Date) {} //?

  tryUse(): boolean {
    const now = +new this.clock(); //?
    if (now < this.readyAt) return false;
    this.readyAt = now + this.ms;
    return true;
  }
}
