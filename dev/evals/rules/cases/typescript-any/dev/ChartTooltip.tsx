import type { TooltipProps } from 'recharts'

interface Point {
  label: string
  value: number
  [extra: string]: any //~
}

type Props = Partial<TooltipProps<number, string>> & { format?: (value: number) => string }

export function ChartTooltip({ active, payload, format = String }: Props) {
  if (!active || !payload?.length) return null
  const point: Point = payload[0].payload //?
  return (
    <div className="tooltip">
      <strong>{point.label}</strong>
      <span>{format(point.value)}</span>
      {Object.entries(point as Record<string, any>).map(([key, value]) => ( //~
        <small key={key}>
          {key}: {value.toString()}
        </small>
      ))}
    </div>
  )
}
