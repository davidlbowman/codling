import { Hono } from 'hono';
import type { Context } from 'hono';

interface Shelf {
  get(id: string): Promise<{ id: string; name: string } | undefined>;
  post(name: string): Promise<string>;
}

export function appRoutes(shelf: Shelf) {
  const app = new Hono();

  app.get('/jars/:id', async (c) => {
    const jar = await shelf.get(c.req.param('id'));
    return jar ? c.json(jar) : c.notFound();
  });

  app.post('/jars', async (c: Context) => {
    const { name } = await c.req.json<{ name: string }>();
    return c.json({ id: await shelf.post(name) }, 201);
  });

  return { fetch: app.fetch, port: 8787 };
}

export const link = (id: string) => new URL(`/jars/${id}`, 'https://jam.example.com').href;
