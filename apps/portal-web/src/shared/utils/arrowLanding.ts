import { BRACKET_DEPTH, bracketPath, moved } from './arrowShape'
import type { Box, Point } from './arrowShape'

export interface ArrowResult {
  kind: 'text' | 'face' | 'framed' | 'group'
  options?: Box
  at?: Box
}

export interface Landing {
  end: Point
  outward: Point
  bracket: string
}

export const END_ROOM = 10
const BRACKET_ROOM = 8
export const UP = { x: 0, y: -1 }
export const DOWN = { x: 0, y: 1 }
export const LEFT = { x: -1, y: 0 }
export const RIGHT = { x: 1, y: 0 }

function middleOf(box: Box, outward: Point): Point {
  const x = (box.left + box.right) / 2
  const y = (box.top + box.bottom) / 2
  return {
    x: x + (outward.x * (box.right - box.left)) / 2,
    y: y + (outward.y * (box.bottom - box.top)) / 2,
  }
}

export function placeBeside(frame: Box, box: Box, outward: Point): Point {
  const edge = middleOf(frame, outward)
  const middle = middleOf(box, outward)
  return outward.x === 0
    ? { x: middle.x, y: edge.y }
    : { x: edge.x, y: middle.y }
}

function sideFacing(box: Box, options: Box): Point {
  const sides = [
    { outward: UP, room: box.top - options.bottom },
    { outward: LEFT, room: box.left - options.right },
    { outward: DOWN, room: options.top - box.bottom },
    { outward: RIGHT, room: options.left - box.right },
  ]
  return sides.reduce((best, side) => (side.room > best.room ? side : best))
    .outward
}

export function landingOf(
  box: Box,
  { kind, options, at }: ArrowResult,
): Landing {
  const facing = options ? sideFacing(box, options) : UP
  const outward = kind === 'text' ? RIGHT : facing
  const edge = placeBeside(box, at ?? box, outward)
  if (kind !== 'group') {
    return { end: moved(edge, outward, END_ROOM), outward, bracket: '' }
  }
  const point = moved(edge, outward, BRACKET_ROOM + BRACKET_DEPTH)
  const length = outward.x === 0 ? box.right - box.left : box.bottom - box.top
  return {
    end: moved(point, outward, END_ROOM),
    outward,
    bracket: bracketPath(point, outward, length),
  }
}
