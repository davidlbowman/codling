import { useLayoutEffect, useState } from 'react'
import { supabase } from '../supabase'

type Clinic = { id: number; name: string; city: string }

export function ClinicPicker({ city, onPick }: { city: string; onPick(clinic: Clinic): void }) {
  const [clinics, setClinics] = useState<Clinic[]>([])

  useLayoutEffect(() => { //~
    supabase
      .from('clinics')
      .select('id, name, city')
      .eq('city', city)
      .then(({ data }) => setClinics(data ?? []))
  }, [city])

  return (
    <select onChange={(e) => onPick(clinics[e.target.selectedIndex])}>
      {clinics.map((clinic) => (
        <option key={clinic.id}>{clinic.name}</option>
      ))}
    </select>
  )
}
