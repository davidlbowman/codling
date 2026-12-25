import { useRef, type MouseEvent } from 'react'

type Emoji = { char: string; name: string }

export function EmojiPicker({ emojis, onPick }: { emojis: Emoji[]; onPick(emoji: Emoji): void }) {
  const root = useRef<HTMLDivElement>(null)

  function click(event: MouseEvent) {
    if (!(event.target instanceof HTMLButtonElement)) return
    const emoji = emojis[Number(event.target.dataset.index)]
    if (emoji) onPick(emoji)
  }

  return (
    <div ref={root} onClick={click}>
      {emojis.map((emoji, index) => (
        <button key={emoji.name} data-index={index} title={`${emoji.name} as unknown as text`}>
          {emoji.char}
        </button>
      ))}
    </div>
  )
}
