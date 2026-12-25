import Fastify from 'fastify'
import metrics from 'fastify-metrics'

export async function build() {
  const app = Fastify({ logger: true })

  // eslint-disable-next-line @typescript-eslint/ban-ts-comment
  // @ts-ignore fastify-metrics has no types for v5 yet //~
  await app.register(metrics, { endpoint: '/metrics' })

  app.get('/health', async () => ({ ok: true }))

  app.addHook('onRequest', async (request) => {
    //@ts-ignore //~
    request.startedAt = performance.now()
  })

  return app
}
