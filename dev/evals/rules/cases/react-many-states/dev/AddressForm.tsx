import * as React from 'react'

type Address = { street: string; city: string; postcode: string; country: string }

export function AddressForm({ saved, onSubmit }: { saved?: Address; onSubmit(address: Address): void }) {
  const [street, setStreet] = React.useState('')
  const [city, setCity] = React.useState('') //~
  const [postcode, setPostcode] = React.useState('') //~
  const [country, setCountry] = React.useState('DE') //~

  const useSaved = () => {
    if (!saved) return
    setStreet(saved.street)
    setCity(saved.city)
    setPostcode(saved.postcode)
    setCountry(saved.country)
  }

  return (
    <form onSubmit={() => onSubmit({ street, city, postcode, country })}>
      <input value={street} onChange={(e) => setStreet(e.target.value)} />
      <input value={city} onChange={(e) => setCity(e.target.value)} />
      <input value={postcode} onChange={(e) => setPostcode(e.target.value)} />
      <input value={country} onChange={(e) => setCountry(e.target.value)} />
      <button type="button" onClick={useSaved}>
        Use my saved address
      </button>
    </form>
  )
}
