export interface Point {
  x: number
  y: number
}

export interface Box {
  left: number
  top: number
  right: number
  bottom: number
}

export type Curve = [from: Point, a: Point, b: Point, to: Point]

const HEAD_ANGLE = 0.72
const SPINE = 16
const SHOULDER = 34
const BREATH = 2.5
export const BRACKET_DEPTH = 2 * SPINE

export function distance(a: Point, b: Point): number {
  const x = b.x - a.x
  const y = b.y - a.y
  return Math.sqrt(x * x + y * y)
}

export function gapTo({ left, top, right, bottom }: Box, { x, y }: Point) {
  const across = Math.max(left - x, 0, x - right)
  const down = Math.max(top - y, 0, y - bottom)
  return Math.sqrt(across * across + down * down)
}

export function moved(point: Point, direction: Point, length: number): Point {
  return {
    x: point.x + direction.x * length,
    y: point.y + direction.y * length,
  }
}

export function turned({ x, y }: Point, angle: number): Point {
  const along = Math.cos(angle)
  const across = Math.sin(angle)
  return { x: x * along - y * across, y: x * across + y * along }
}

export function pointAt([from, a, b, to]: Curve, share: number): Point {
  const rest = 1 - share
  const first = rest * rest * rest
  const second = 3 * rest * rest * share
  const third = 3 * rest * share * share
  const last = share * share * share
  return {
    x: from.x * first + a.x * second + b.x * third + to.x * last,
    y: from.y * first + a.y * second + b.y * third + to.y * last,
  }
}

export function pointsOn(curve: Curve, count: number): Point[] {
  return Array.from({ length: count + 1 }, (_, index) =>
    pointAt(curve, index / count),
  )
}

export function bowOf(points: Point[]): number {
  const [from = { x: 0, y: 0 }] = points
  const to = points.at(-1) ?? from
  const span = distance(from, to) || 1
  const sides = points.map(
    ({ x, y }) =>
      ((to.x - from.x) * (y - from.y) - (to.y - from.y) * (x - from.x)) / span,
  )
  return (Math.max(...sides) - Math.min(...sides)) / span
}

function written({ x, y }: Point): string {
  return `${Math.round(x * 10) / 10} ${Math.round(y * 10) / 10}`
}

export function curvePath([from, ...bends]: Curve): string {
  return `M${written(from)}C${bends.map(written).join(' ')}`
}

export function headPath(tip: Point, back: Point, size: number): string {
  const one = moved(tip, turned(back, HEAD_ANGLE), size)
  const other = moved(tip, turned(back, -HEAD_ANGLE), size)
  return `M${written(one)}L${written(tip)}L${written(other)}`
}

export function bracketPath(
  point: Point,
  outward: Point,
  length: number,
): string {
  const end = length / 2
  const shoulder = Math.min(SHOULDER, end / 3)
  const third = (end - 2 * shoulder) / 3
  const reach = Math.min(third, (shoulder * 2) / 3)
  const lift = (BREATH * reach) / third
  const place = (along: number, depth: number) =>
    written({
      x: point.x - outward.x * depth - outward.y * along,
      y: point.y - outward.y * depth + outward.x * along,
    })
  const bend = (side: number, ...corners: [along: number, depth: number][]) =>
    `C${corners.map(([along, depth]) => place(side * along, depth)).join(' ')}`
  const inner = end - shoulder
  return [
    `M${place(-end, BRACKET_DEPTH)}`,
    bend(-1, [end, SPINE + 5], [end - shoulder / 3, SPINE], [inner, SPINE]),
    bend(
      -1,
      [inner - third, SPINE],
      [shoulder + third, SPINE + BREATH],
      [shoulder, SPINE],
    ),
    bend(-1, [shoulder - reach, SPINE - lift], [1, SPINE - 3], [0, 0]),
    bend(1, [1, SPINE - 3], [shoulder / 3, SPINE], [shoulder, SPINE]),
    bend(
      1,
      [shoulder + third, SPINE],
      [inner - third, SPINE - BREATH],
      [inner, SPINE],
    ),
    bend(
      1,
      [inner + reach, SPINE + lift],
      [end, SPINE + 5],
      [end, BRACKET_DEPTH],
    ),
  ].join('')
}
