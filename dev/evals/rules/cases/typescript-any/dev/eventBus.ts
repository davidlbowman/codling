type Handler<T = any> = (payload: T) => void //~

export class EventBus {
  private handlers = new Map<string, Set<Handler>>()

  on(event: string, handler: Handler) {
    const set = this.handlers.get(event) ?? new Set()
    set.add(handler)
    this.handlers.set(event, set)
    return () => set.delete(handler)
  }

  emit(event: string, payload: unknown) {
    this.handlers.get(event)?.forEach((handler) => handler(payload))
  }

  once(event: string): Promise<any> { //~
    return new Promise((resolve) => {
      const off = this.on(event, (payload) => {
        off()
        resolve(payload)
      })
    })
  }
}
