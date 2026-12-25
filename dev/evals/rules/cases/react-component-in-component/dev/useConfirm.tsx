import { useState } from 'react'
import { Modal } from '../ui/Modal'

type Pending = { message: string; resolve(ok: boolean): void }

export function useConfirm() {
  const [pending, setPending] = useState<Pending | null>(null)

  const confirm = (message: string) =>
    new Promise<boolean>((resolve) => setPending({ message, resolve }))

  const answer = (ok: boolean) => {
    pending?.resolve(ok)
    setPending(null)
  }

  const ConfirmDialog = () => //~
    pending && (
      <Modal onClose={() => answer(false)}>
        <p>{pending.message}</p>
        <button onClick={() => answer(true)}>Yes</button>
        <button onClick={() => answer(false)}>No</button>
      </Modal>
    )

  return { confirm, ConfirmDialog }
}
