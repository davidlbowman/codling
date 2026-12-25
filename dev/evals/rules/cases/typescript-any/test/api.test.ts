import request from 'supertest'
import { app } from '../app'

describe('GET /plans', () => {
  it('lists every plan with a price', async () => {
    const { body } = await request(app).get('/plans')
    body.plans.forEach((plan: any) => expect(plan.price).toEqual(jasmine.any(Number)))
  })

  it('hides internal plans', async () => {
    const response: any = await request(app).get('/plans?all=1')
    expect(response.status).toBe(200)
    expect(response.body.plans.map((plan: any) => plan.id)).not.toContain('internal')
  })
})
