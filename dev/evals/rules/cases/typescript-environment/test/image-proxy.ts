import { Hono } from 'hono';
import { env } from 'hono/adapter';

type Bindings = { IMAGES: { get(key: string): Promise<ReadableStream | null> }; SIGNING_KEY: string };

export const app = new Hono<{ Bindings: Bindings }>();

app.get('/images/:key', async (c) => {
  const image = await c.env.IMAGES.get(c.req.param('key')); //?
  if (!image) return c.notFound();
  return c.body(image, 200, { 'cache-control': 'public, max-age=86400' });
});

app.get('/signed/:key', (c) => {
  const { SIGNING_KEY } = env(c); //?
  return c.req.query('signature') === `${SIGNING_KEY}:${c.req.param('key')}`
    ? c.redirect(`/images/${c.req.param('key')}`)
    : c.text('Bad signature', 403);
});
