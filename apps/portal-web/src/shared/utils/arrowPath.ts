import {
  DOWN,
  END_ROOM,
  landingOf,
  LEFT,
  placeBeside,
  RIGHT,
  UP,
  type ArrowResult,
} from './arrowLanding'
import {
  curvePath,
  distance,
  gapTo,
  headPath,
  moved,
  type Box,
  type Point,
} from './arrowShape'

import { leavesFrom, strokesOf, type Start, type Stroke } from './arrowStroke'

export interface ArrowScene {
  from: Box
  option?: Box
  to: Box
  bounds: Box
  walls: Box[]
  faces: Box[]
  result?: ArrowResult
}

export interface Arrow {
  line: string
  head: string
  bracket: string
  start: Point
  end: Point
}

const START_ROOM = 8
const ROOM = 16
const HEAD = 13
const LEAST_GAP = 27
const LEAVING = 32
const AWAY_COST = 2
const FULL_SHARE = 0.5
const SIMILAR = 30
const WIDE_ROOM = 80

const SHARES = [0, -0.4, 0.4]

function sidesOf(from: Box, near: Box): Point[] {
  const across = (near.right - near.left) / (from.right - from.left)
  const down = (near.bottom - near.top) / (from.bottom - from.top)
  if (down > across && down >= FULL_SHARE) return [UP, DOWN]
  return [UP, DOWN, LEFT, RIGHT]
}

function startsOf({ from, option }: ArrowScene): Start[] {
  const near = option ?? from
  return sidesOf(from, near).flatMap((outward) => {
    const edge = placeBeside(from, near, outward)
    const inside = distance(edge, placeBeside(near, near, outward))
    const width =
      outward.x === 0 ? near.right - near.left : near.bottom - near.top
    return SHARES.map((share) => {
      const along = { x: Math.abs(outward.y), y: Math.abs(outward.x) }
      return {
        point: moved(moved(edge, along, share * width), outward, START_ROOM),
        outward,
        offset: Math.abs(share * width) + inside * AWAY_COST,
      }
    })
  })
}

function isInside(bounds: Box, { x, y }: Point): boolean {
  return (
    x >= bounds.left &&
    x <= bounds.right &&
    y >= bounds.top &&
    y <= bounds.bottom
  )
}

function isFree(
  point: Point,
  start: Point,
  scene: ArrowScene,
  others: Box[],
): boolean {
  const isLeaving = distance(start, point) < LEAVING
  return (
    isInside(scene.bounds, point) &&
    gapTo(scene.to, point) >= END_ROOM - 1 &&
    gapTo(scene.from, point) >= (isLeaving ? START_ROOM - 1 : ROOM) &&
    others.every((box) => gapTo(box, point) >= ROOM)
  )
}

function roomAround(points: Point[], others: Box[]): number {
  return Math.min(
    WIDE_ROOM,
    ...others.flatMap((box) => points.map((point) => gapTo(box, point))),
  )
}

function gapBetween(a: Box, b: Box): number {
  return Math.hypot(
    Math.max(0, a.left - b.right, b.left - a.right),
    Math.max(0, a.top - b.bottom, b.top - a.bottom),
  )
}

export function findArrow(scene: ArrowScene): Arrow | null {
  const { from, to, faces, result } = scene
  if (gapBetween(from, to) < LEAST_GAP) return null
  const others = [...scene.walls, ...faces]
  const { end, outward, bracket } = landingOf(to, {
    kind: 'face',
    options: from,
    ...result,
  })
  const starts = startsOf(scene).filter(({ point }) =>
    isFree(point, point, scene, others),
  )
  let least = Infinity
  const free: Stroke[] = []
  for (const leave of leavesFrom(starts, end, outward)) {
    if (leave.least >= least + SIMILAR) break
    const isClear = (point: Point) => isFree(point, leave.from, scene, others)
    for (const stroke of strokesOf(leave, end, isClear)) {
      if (stroke.cost >= least + SIMILAR) continue
      if (!stroke.points.every(isClear)) continue
      least = Math.min(least, stroke.cost)
      free.push(stroke)
    }
  }
  if (free.length === 0) return null
  const best = free
    .filter(({ cost }) => cost < least + SIMILAR)
    .sort((one, other) => one.cost - other.cost)
    .map((stroke) => ({ ...stroke, room: roomAround(stroke.points, others) }))
    .reduce((one, other) => (other.room > one.room + 4 ? other : one))
  const [start, , bend] = best.curve
  const span = distance(bend, end)
  const back = { x: (bend.x - end.x) / span, y: (bend.y - end.y) / span }
  return {
    line: curvePath(best.curve),
    head: headPath(end, back, HEAD),
    bracket,
    start,
    end,
  }
}
