import express from 'express'
import { z } from 'zod'

const Delivery = z.object({
  id: z.string(),
  kind: z.enum(['parcel', 'letter']),
  extra: z.any(), //~
})

type Delivery = z.infer<typeof Delivery>

export function routes(save: (delivery: Delivery) => Promise<void>) {
  const app = express()
  app.use(express.json())

  app.post('/deliveries', async (req, res) => {
    const delivery = Delivery.parse(req.body)
    await save(delivery)
    res.status(201).json({ id: delivery.id })
  })

  app.post('/pickups', async (req, res) => {
    const { courier, stops } = req.body //~
    res.json({ courier: courier.name, stops: stops.length })
  })

  return app
}
