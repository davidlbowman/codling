import { useMemo } from 'react'
import { DataTable, type ColumnDef } from '../ui/DataTable'
import { VirtualList } from '../ui/VirtualList'
import { StatusPill } from './StatusPill'

type Shipment = { id: string; carrier: string; status: 'moving' | 'held' }

export function Shipments({ rows, compact }: { rows: Shipment[]; compact: boolean }) {
  const columns = useMemo<ColumnDef<Shipment>[]>(
    () => [
      { accessorKey: 'carrier', header: 'Carrier' },
      { accessorKey: 'status', cell: ({ row }) => <StatusPill status={row.original.status} /> }, //?
    ],
    [],
  )

  if (compact) {
    return (
      <VirtualList
        items={rows}
        renderItem={(row) => <StatusPill key={row.id} status={row.status} />}
        renderEmpty={() => <p>Nothing on the road</p>}
      />
    )
  }
  return <DataTable columns={columns} data={rows} />
}
