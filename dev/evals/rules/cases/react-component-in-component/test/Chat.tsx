import { observer } from 'mobx-react-lite'
import type { ChatStore } from './ChatStore'

function Bubble({ text, mine }: { text: string; mine: boolean }) {
  return <p className={mine ? 'mine' : 'theirs'}>{text}</p>
}

// Component order matters here: function Typing() used to sit inside Chat.
const Typing = observer(({ store }: { store: ChatStore }) => (store.typing ? <em>typing</em> : null))

export const Chat = observer(({ store }: { store: ChatStore }) => {
  const Send = async () => {
    await store.send(store.draft)
    store.draft = ''
  }
  const bubbles = store.messages.map(function (message) {
    return <Bubble key={message.id} text={message.text} mine={message.author === store.me} />
  })

  return (
    <div>
      {bubbles}
      <Typing store={store} />
      <textarea value={store.draft} onChange={(e) => (store.draft = e.target.value)} />
      <button onClick={Send}>Send</button>
    </div>
  )
})
