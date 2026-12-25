export interface Service {
  start(): Promise<void>
}

const services = new Map<string, Service>()

export function register(name: string, service: Service) {
  services.set(name, service)
}

export function lookup<T>(name: string): T {
  const found: unknown = services.get(name)
  return found as T //~
}

export function convert<To>(value: Service): To {
  return <To>(<unknown>value) //~
}

export async function startAll() {
  await Promise.all([...services.values()].map((service) => service.start()))
}
