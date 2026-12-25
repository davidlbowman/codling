import { Patch, applyPatches, enablePatches, produceWithPatches } from 'immer' //~
import { Document } from './document' //~

enablePatches()

type Step = { undo: Patch[]; redo: Patch[] }

export class UndoStack {
  private readonly done: Step[] = []
  private readonly undone: Step[] = []

  constructor(private current: Document) {}

  change(edit: (draft: Document) => void): Document {
    const [next, redo, undo] = produceWithPatches(this.current, edit)
    this.done.push({ undo, redo })
    this.undone.length = 0
    return (this.current = next)
  }

  undo(): Document {
    const step = this.done.pop()
    if (!step) return this.current
    this.undone.push(step)
    return (this.current = applyPatches(this.current, step.undo))
  }
}
