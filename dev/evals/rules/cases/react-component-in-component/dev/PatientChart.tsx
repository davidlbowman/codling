import { useState, type FC, type PropsWithChildren } from 'react'
import { withPermission } from '../auth/withPermission'
import { VitalsPanel } from './VitalsPanel'
import { NotesPanel } from './NotesPanel'

type Tab = 'vitals' | 'notes'

export const PatientChart: FC<{ patientId: string; role: string }> = ({ patientId, role }) => {
  const [tab, setTab] = useState<Tab>('vitals')
  const GuardedNotes = withPermission(NotesPanel, role) //~

  const Panel: FC<PropsWithChildren<{ name: Tab }>> = function ({ name, children }) { //~
    if (name !== tab) return null
    return <div role="tabpanel">{children}</div>
  }

  return (
    <main>
      <button onClick={() => setTab('vitals')}>Vitals</button>
      <button onClick={() => setTab('notes')}>Notes</button>
      <Panel name="vitals">
        <VitalsPanel patientId={patientId} />
      </Panel>
      <Panel name="notes">
        <GuardedNotes patientId={patientId} />
      </Panel>
    </main>
  )
}
