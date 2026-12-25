import type { SVGProps } from 'react'

type Props = SVGProps<SVGSVGElement> & { name: string; spin?: boolean }

export function SvgIcon({ name, spin, ...rest }: Props) {
  return (
    <svg
      {...rest}
      // @ts-expect-error React 18 has no type for inert, 19 does
      inert=""
      className={spin ? 'spin' : undefined}
    >
      <use href={`/icons.svg#${name}`} />
    </svg>
  )
}

export function Stamp(props: { text: string }) {
  return (
    // @ts-ignore //~
    <marquee behavior="alternate">{props.text}</marquee>
  )
}
