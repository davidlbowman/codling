import { Component, createElement } from 'react'
import { PaymentElement } from '@stripe/react-stripe-js'

type Step = 'address' | 'payment'
type Props = { country: string; onDone(): void }

export class Checkout extends Component<Props, { step: Step }> {
  state: { step: Step } = { step: 'address' }

  next = () => {
    if (this.state.step === 'payment') this.props.onDone()
    else this.setState({ step: 'payment' })
  }

  render() {
    const { country } = this.props
    const Address = () => { //~
      return createElement('input', { name: 'postcode', placeholder: country === 'US' ? 'ZIP' : 'Postcode' })
    }
    const steps = {
      Payment() { //~
        return <PaymentElement />
      },
    }

    return (
      <form onSubmit={this.next}>
        {this.state.step === 'address' ? <Address /> : <steps.Payment />}
        <button type="submit">Continue</button>
      </form>
    )
  }
}
