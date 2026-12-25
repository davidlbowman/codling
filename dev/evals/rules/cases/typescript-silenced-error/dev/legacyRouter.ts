// @ts-nocheck //~
import { parse } from './query'

const routes = []

export function route(pattern, handler) {
  routes.push({ pattern: new RegExp('^' + pattern + '$'), handler })
}

export function dispatch(url) {
  const [path, query] = url.split('?')
  for (const { pattern, handler } of routes) {
    const match = path.match(pattern)
    if (match) return handler(...match.slice(1), parse(query))
  }
  return null
}
