export interface Enemy {
  id: number;
  kind: 'slime' | 'bat';
  health: number;
}

const health: Record<Enemy['kind'], number> = { slime: 10, bat: 4 };

export class World {
  private readonly enemies = new Map<number, Enemy>();
  private nextId = 1;

  spawn(kind: Enemy['kind']): Enemy {
    const enemy = { id: this.nextId++, kind, health: health[kind] };
    this.enemies.set(enemy.id, enemy);
    return enemy;
  }

  /** Every bat turns into two, like fork() does with a process. */
  fork(): void {
    const bats = [...this.enemies.values()].filter((enemy) => enemy.kind === 'bat');
    for (const bat of bats) this.spawn(bat.kind);
  }

  kill(id: number): boolean {
    return this.enemies.delete(id);
  }
}

export function startWave(world: World, wave: number): Enemy[] {
  return Array.from({ length: wave * 3 }, (_, i) => world.spawn(i % 3 === 0 ? 'bat' : 'slime'));
}
