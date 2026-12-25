import { useEffect, useState } from 'react'
import { emptyBoard, isFull, winnerOf, type Board } from './rules'

export function GameBoard({ onWin }: { onWin(who: string): void }) {
  const [board, setBoard] = useState<Board>(emptyBoard)
  const [turn, setTurn] = useState<'x' | 'o'>('x')
  const winner = winnerOf(board)

  function play(cell: number) {
    if (winner || board[cell]) return
    const next = board.with(cell, turn)
    setBoard(next)
    setTurn(turn === 'x' ? 'o' : 'x')
    const who = winnerOf(next)
    if (who) onWin(who)
  }

  return (
    <div className="board">
      {board.map((mark, cell) => (
        <button key={cell} onClick={() => play(cell)}>
          {mark}
        </button>
      ))}
      {isFull(board) && <button onClick={() => setBoard(emptyBoard)}>Again</button>}
    </div>
  )
}

export function BoardSound({ winner }: { winner?: string }) {
  useEffect(() => {
    if (winner) void new Audio('/win.mp3').play()
  }, [winner])
  return null
}
