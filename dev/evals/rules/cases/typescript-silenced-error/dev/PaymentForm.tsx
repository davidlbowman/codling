import { useRef, type FormEvent } from 'react'
import { CardField } from '@acme/legacy-forms'

type Props = { amount: number; onPaid(receipt: string): void }

export function PaymentForm({ amount, onPaid }: Props) {
  const card = useRef<{ pay(cents: number): Promise<string> }>(null)

  async function submit(event: FormEvent) {
    event.preventDefault()
    const receipt = await card.current?.pay(amount)
    if (receipt) onPaid(receipt)
  }

  return (
    <form onSubmit={submit}>
      {/* @ts-ignore */}{/*~*/}
      <CardField ref={card} currency="EUR" />
      <label>
        {/* @ts-expect-error legacy-forms types say number, but it takes text since 4.2 */}
        <CardField kind="cvc" maxLength="4" />
      </label>
      <button>Pay {amount}</button>
    </form>
  )
}
