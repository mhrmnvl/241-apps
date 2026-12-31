import {
  bowOf,
  distance,
  moved,
  pointAt,
  pointsOn,
  turned,
  type Curve,
  type Point,
} from './arrowShape'

export interface Start {
  point: Point
  outward: Point
  offset: number
}

interface Leave {
  from: Point
  out: Point
  into: Point
  span: number
  extra: number
  least: number
}

export interface Stroke {
  curve: Curve
  points: Point[]
  cost: number
}

const LEAST_RADIUS = 26
const SAMPLES = 24
const TILTS = [0, -0.35, 0.35, -0.75, 0.75, -1.2, 1.2]
const REACHES = [0.3, 0.55, 0.95]
const KNEE_COST = 45
const TURN_COST = 45
const TILT_COST = 45
const LEAST_BOW = 0.1
const STIFF_COST = 420
const GLANCES = [0.5, 0.25, 0.75]

function costOf(points: Point[]): number | null {
  let length = 0
  let bending = 0
  let changes = 0
  let hand = 0
  let sharpest = 0
  let before = { x: 0, y: 0 }
  for (let index = 1; index < points.length; index += 1) {
    const from = points[index - 1]
    const to = points[index]
    if (!from || !to) return null
    const along = { x: to.x - from.x, y: to.y - from.y }
    const step = distance(from, to)
    if (index > 1) {
      const turn = Math.atan2(
        before.x * along.y - before.y * along.x,
        before.x * along.x + before.y * along.y,
      )
      if (Math.abs(turn) * LEAST_RADIUS > step) return null
      sharpest = Math.max(sharpest, Math.abs(turn) / step)
      if (Math.abs(turn) > 0.004 && Math.sign(turn) !== hand) {
        if (hand !== 0) changes += 1
        if (changes > 1) return null
        hand = Math.sign(turn)
      }
      bending += Math.abs(turn)
    }
    before = along
    length += step
  }
  if (bending > Math.PI * 1.25) return null
  const stiffness = Math.max(0, 1 - bowOf(points) / LEAST_BOW)
  return (
    length +
    bending * TURN_COST +
    stiffness * STIFF_COST +
    sharpest * length * KNEE_COST
  )
}

export function leavesFrom(starts: Start[], end: Point, back: Point): Leave[] {
  return starts
    .flatMap((start) =>
      TILTS.flatMap((leaving) =>
        TILTS.map((arriving) => {
          const out = turned(start.outward, leaving)
          const into = turned(back, arriving)
          const bend = Math.acos(
            Math.max(-1, Math.min(1, -out.x * into.x - out.y * into.y)),
          )
          const tilt = Math.abs(leaving) + Math.abs(arriving)
          const extra = tilt * TILT_COST + start.offset
          const span = distance(start.point, end)
          const least = span + bend * TURN_COST + extra
          return { from: start.point, out, into, span, extra, least }
        }),
      ),
    )
    .sort((one, other) => one.least - other.least)
}

export function strokesOf(
  leave: Leave,
  end: Point,
  isFree: (point: Point) => boolean,
): Stroke[] {
  const { from, out, into, span, extra } = leave
  return REACHES.flatMap((first) =>
    REACHES.flatMap((last) => {
      const curve: Curve = [
        from,
        moved(from, out, span * first),
        moved(end, into, span * last),
        end,
      ]
      if (!GLANCES.every((share) => isFree(pointAt(curve, share)))) return []
      const points = pointsOn(curve, SAMPLES)
      const cost = costOf(points)
      return cost === null ? [] : [{ curve, points, cost: cost + extra }]
    }),
  )
}
