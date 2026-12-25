import { useState } from 'react'
import { moveCard, type Board, type Card } from './board'

export function Kanban({ initial }: { initial: Board }) {
  const [board, setBoard] = useState(initial)
  const [dragging, setDragging] = useState<Card | null>(null)
  const [dragFrom, setDragFrom] = useState<string | null>(null) //~
  const [isDragging, setIsDragging] = useState(false) //~

  const stopDrag = () => (setDragging(null), setDragFrom(null), setIsDragging(false))
  const startDrag = (card: Card, column: string) => {
    setDragging(card)
    setDragFrom(column)
    setIsDragging(true)
  }
  const drop = (column: string) => {
    if (dragging && dragFrom) setBoard(moveCard(board, dragging, dragFrom, column))
    stopDrag()
  }

  return (
    <div data-dragging={isDragging}>
      {board.columns.map((column) => (
        <section key={column.id} onDrop={() => drop(column.id)}>
          {column.cards.map((card) => (
            <p key={card.id} draggable onDragStart={() => startDrag(card, column.id)}>
              {card.title}
            </p>
          ))}
        </section>
      ))}
    </div>
  )
}
