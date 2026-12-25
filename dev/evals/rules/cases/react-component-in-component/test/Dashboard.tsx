import { useCallback, useMemo, type ComponentType } from 'react'
import { BarChart, LineChart } from '@tremor/react'
import { WidgetGrid } from './WidgetGrid'

type Widget = { id: string; kind: 'bar' | 'line'; points: { day: string; value: number }[] }

const CHARTS: Record<Widget['kind'], ComponentType<{ data: Widget['points']; index: string; categories: string[] }>> = {
  bar: BarChart,
  line: LineChart,
}

export function Dashboard({ widgets, dense }: { widgets: Widget[]; dense: boolean }) {
  const sorted = useMemo(() => [...widgets].sort((a, b) => a.id.localeCompare(b.id)), [widgets])

  const Tile = useCallback( //?
    ({ widget }: { widget: Widget }) => {
      const Chart = CHARTS[widget.kind]
      return <Chart data={widget.points} index="day" categories={['value']} />
    },
    [],
  )

  return (
    <WidgetGrid gap={dense ? 4 : 16}>
      {sorted.map((widget) => (
        <Tile key={widget.id} widget={widget} />
      ))}
    </WidgetGrid>
  )
}
