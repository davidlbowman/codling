export type Attempt<T> = { ok: true; value: T } | { ok: false; error: unknown }

export async function retry<T>(times: number, run: () => Promise<T>): Promise<Attempt<T>> {
  let last: unknown
  for (let i = 0; i < times; i++) {
    try {
      return { ok: true, value: await run() }
    } catch (error) {
      last = error
    }
  }
  return { ok: false, error: last }
}

export function messageOf(error: unknown): string {
  if (error instanceof Error) return error.message
  if (typeof error === 'string') return error
  return 'any other error'
}

export const anyFailed = (attempts: Attempt<unknown>[]) => attempts.some((attempt) => !attempt.ok)
