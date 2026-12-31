import {
  boxOf,
  clipped,
  drawingBoxes,
  FACES,
  framed,
  isWhole,
  joined,
  hasDrawing,
  ROWS,
  textBoxes,
} from './arrowBoxes'
import type { ArrowResult } from './arrowLanding'
import type { ArrowScene } from './arrowPath'
import type { Box } from './arrowShape'

const FRAMES = [
  '.atom-grid',
  '.book-shelf',
  '.calendar-grid',
  '.campus-map',
  '.graduates-interests',
  '.journey-road',
  '.marker-tabs',
  '.structure-levels',
  '.vision-gate',
  '.visit-choices',
  '.works-board',
].join()
const ZONES = '[data-arrow-avoid]'
const SIDE_ROOM = 16
const CARD_ROOM = -8
const NARROW = 900
const SCREEN_ROOM = 4
const EDGE_ROOM = 36
const STILL = /color|fill|stroke|opacity|shadow/

function startOf(option: Element): Pick<ArrowScene, 'from' | 'option'> | null {
  const frame = option.closest(FRAMES)
  const box = frame
    ? clipped(option, option.getBoundingClientRect())
    : boxOf(option)
  if (!box) return null
  if (frame) return { from: framed(frame), option: box }
  return { from: isWhole(option) ? framed(option) : box }
}

function withinRow(elements: Element[], box: Box | null): Box | null {
  const row = elements[0]?.closest(ROWS)
  if (!row || !box) return box
  const { left, top, right, bottom } = row.getBoundingClientRect()
  const style = getComputedStyle(row)
  const pad = (side: string) => parseFloat(side) || 0
  return {
    left: Math.max(box.left, left + pad(style.paddingLeft)),
    top: Math.max(box.top, top + pad(style.paddingTop)),
    right: Math.min(box.right, right - pad(style.paddingRight)),
    bottom: Math.min(box.bottom, bottom - pad(style.paddingBottom)),
  }
}

function shifted(box: Box, origin: Box): Box {
  return {
    left: box.left - origin.left,
    top: box.top - origin.top,
    right: box.right - origin.left,
    bottom: box.bottom - origin.top,
  }
}

export function partOf(drawing: Element): Element | null {
  return drawing.closest('article, section, [data-slot="card"]')
}

export function reveal(option: Element) {
  const row = option.closest(ROWS)
  if (!row) return
  const limit = row.getBoundingClientRect()
  const box = option.getBoundingClientRect()
  const room = parseFloat(getComputedStyle(row).scrollPaddingInline) || 0
  const before = box.left - limit.left - room
  const after = box.right - limit.right + room
  if (before < 0) row.scrollLeft += before
  else if (after > 0) row.scrollLeft += after
}

function firstLine(result: Element): Box | null {
  const lines = textBoxes(result, () => false)
  const [first] = lines
  return first
    ? joined(lines.filter(({ top }) => top < (first.top + first.bottom) / 2))
    : boxOf(result)
}

function kindOf(results: Element[]): ArrowResult['kind'] {
  const [result] = results
  if (!result || results.length > 1) return 'group'
  if (frameOf(result)) return 'framed'
  return isWhole(result) || hasDrawing(result) ? 'face' : 'text'
}

function frameOf(result: Element): Element | null {
  return result.parentElement?.closest(FRAMES) ?? null
}

export function readScene(
  drawing: Element,
  option: Element,
  results: Element[],
  options: Element[] = [option],
): ArrowScene | null {
  const part = partOf(drawing)
  const start = startOf(option)
  const kind = kindOf(results)
  const [result] = results
  const around = result && kind === 'framed' ? frameOf(result) : null
  const own = around ? [around] : results
  const group = joined(options.flatMap((one) => boxOf(one) ?? []))
  const to =
    kind === 'text' && result
      ? firstLine(result)
      : withinRow(own, joined(own.flatMap((one) => boxOf(one) ?? [])))
  const at = around && result ? boxOf(result) : null
  const frame = option.closest(FRAMES) ?? option
  if (!part || !start || !to) return null
  const isOwn = (element: Element) =>
    drawing.contains(element) ||
    frame.contains(element) ||
    own.some((one) =>
      kind === 'text' ? one === element : one.contains(element),
    )
  const faces = [...part.querySelectorAll(FACES)].filter(
    (face) => !face.contains(drawing) && !isOwn(face),
  )
  const isHidden = (element: Element) =>
    isOwn(element) ||
    (element instanceof SVGElement &&
      results.some((one) => element.contains(one))) ||
    faces.some((face) => face.contains(element))
  const area = part.getBoundingClientRect()
  const screen = document.documentElement.clientWidth
  const sideRoom = part.matches('[data-slot="card"]') ? CARD_ROOM : SIDE_ROOM
  const aside = part.matches('article') && screen >= NARROW ? 0 : sideRoom
  const origin = drawing.getBoundingClientRect()
  const shift = (box: Box) => shifted(box, origin)
  return {
    ...start,
    from: shift(start.from),
    option: start.option && shift(start.option),
    to: shift(to),
    result: {
      kind,
      options: group ? shift(group) : undefined,
      at: at ? shift(at) : undefined,
    },
    bounds: shift({
      left: Math.max(area.left - aside, SCREEN_ROOM),
      top: area.top,
      right: Math.min(area.right + aside, screen - SCREEN_ROOM),
      bottom: area.bottom - (part.matches('section') ? EDGE_ROOM : 0),
    }),
    walls: [...textBoxes(part, isHidden), ...drawingBoxes(part, isHidden)].map(
      shift,
    ),
    faces: [...faces, ...part.querySelectorAll(ZONES)].flatMap((face) => {
      const box = clipped(face, framed(face))
      return box ? [shift(box)] : []
    }),
  }
}

function runningMoves(part: Element): CSSTransition[] {
  if (typeof CSSTransition === 'undefined') return []
  return part
    .getAnimations({ subtree: true })
    .filter((move) => move instanceof CSSTransition)
    .filter(({ transitionProperty }) => !STILL.test(transitionProperty))
}

export function atRest<T>(part: Element, measure: () => T): T {
  const moves = runningMoves(part).map((move) => ({
    move,
    time: move.currentTime,
    end: move.effect?.getComputedTiming().endTime,
  }))
  for (const { move, end } of moves) move.currentTime = end ?? null
  const result = measure()
  for (const { move, time } of moves) move.currentTime = time
  return result
}
