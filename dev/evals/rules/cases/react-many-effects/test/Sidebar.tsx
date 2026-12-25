import { Component } from 'react'
import { reaction, makeAutoObservable } from 'mobx'
import { observer } from 'mobx-react'

class SidebarState {
  open = true
  width = 280
  constructor() {
    makeAutoObservable(this)
  }
}

@observer
export class Sidebar extends Component<{ onResize(width: number): void }> {
  state = new SidebarState()
  dispose = reaction(
    () => (this.state.open ? this.state.width : 0),
    (width) => this.props.onResize(width),
  )

  componentWillUnmount() {
    this.dispose()
  }

  render() {
    return (
      <aside style={{ width: this.state.width }} hidden={!this.state.open}>
        <button onClick={() => (this.state.open = false)}>Close</button>
      </aside>
    )
  }
}
