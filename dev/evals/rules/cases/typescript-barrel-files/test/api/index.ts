import client from './client'
import type { ApiOptions } from './options'

export { default as createClient } from './create-client' //~
export type { ApiOptions } //~

const defaults: ApiOptions = {
  baseUrl: '/api/v2',
  timeoutMs: 8_000,
}

export function withDefaults(options: Partial<ApiOptions>): ApiOptions {
  return { ...defaults, ...options }
}

export default client //~
