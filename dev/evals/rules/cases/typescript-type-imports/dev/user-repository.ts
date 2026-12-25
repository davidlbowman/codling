import { Pool, PoolClient } from 'pg'; //~
import { EventEmitter } from 'node:events'; //~
import { z } from 'zod';
import { UserSchema } from './user-schema'; //~

type User = z.infer<typeof UserSchema>;

const Id = z.uuid();

export class UserRepository {
  private readonly pool = new Pool({ max: 5 });

  constructor(private readonly events: EventEmitter) {}

  async find(id: string): Promise<User | undefined> {
    const { rows } = await this.pool.query<User>('select * from users where id = $1', [Id.parse(id)]);
    return rows[0];
  }

  async remove(client: PoolClient, id: string): Promise<void> {
    await client.query('delete from users where id = $1', [id]);
    this.events.emit('user-removed', id);
  }
}
