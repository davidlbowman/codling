type Entity = { x: number; y: number; update?(delta: number): void }

export class Loop {
  private last = 0
  private entities: Entity[] = []

  add(...entities: Entity[]) {
    this.entities.push(...entities)
  }

  tick = (now: number) => {
    const delta = now - this.last
    this.last = now
    for (const entity of this.entities) {
      /*
       * @ts-expect-error */ //~
      entity.update(delta)
    }
    // @ts-expect-error TODO //~
    window.debugDelta = delta.toFixed()
    requestAnimationFrame(this.tick)
  }
}
