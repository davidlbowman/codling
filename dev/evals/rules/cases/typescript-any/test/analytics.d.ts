declare module 'old-carousel' //?

declare module '*.svg' {
  const url: string
  export default url
}

interface Window {
  dataLayer: Array<Record<string, unknown>>
  gtag(command: 'event', name: string, params?: { [key: string]: any }): void //~
  __STATE__: any //~
}

declare namespace Analytics {
  type Value = string | number | boolean
  function track(name: string, values?: Record<string, Value>): void
}
