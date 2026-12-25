import { lazy, Suspense, Component, type ReactNode } from 'react'

type Plugin = { id: string; load(): Promise<{ default: () => ReactNode }> }

export function PluginHost({ plugin, onCrash }: { plugin: Plugin; onCrash(id: string): void }) {
  const View = lazy(plugin.load) //~

  class Boundary extends Component<{ children: ReactNode }, { failed: boolean }> { //~
    state = { failed: false }
    static getDerivedStateFromError() {
      return { failed: true }
    }
    componentDidCatch() {
      onCrash(plugin.id)
    }
    render() {
      return this.state.failed ? <p>This plugin stopped working.</p> : this.props.children
    }
  }

  return (
    <Boundary>
      <Suspense fallback={<p>Loading</p>}>
        <View />
      </Suspense>
    </Boundary>
  )
}
