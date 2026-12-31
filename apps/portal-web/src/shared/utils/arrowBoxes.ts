import type { Box } from './arrowShape'

export const FACES = [
  '[data-slot="button"]:not([data-variant="link"])',
  '[data-slot="card"]',
  '[data-slot="tabs-list"]',
  '.atom-key',
  '.book',
  '.calendar-day',
  '.letters-envelope',
  '.library-open',
  '.marker-frame',
  '.marker-panel',
  '.marker-tabs',
  '.person-arch',
  '.vision-gate',
  '.visit-day',
  '.work-note',
].join()
const FIELDS = 'input, [role="combobox"]'
const DRAWINGS =
  'img, svg, input, textarea, [data-slot="slider"], [role="combobox"], .journey-dot, .challenge-dot'
export const ROWS = '.sliding-row'
const BAR_FRAME = 9
const INK = 4
const NUMBER_ROOM = 24

export function joined(boxes: Box[]): Box | null {
  if (boxes.length === 0) return null
  return {
    left: Math.min(...boxes.map(({ left }) => left)),
    top: Math.min(...boxes.map(({ top }) => top)),
    right: Math.max(...boxes.map(({ right }) => right)),
    bottom: Math.max(...boxes.map(({ bottom }) => bottom)),
  }
}

export function clipped(element: Element, box: Box): Box | null {
  const row = element.closest(ROWS)
  if (!row || row === element) return hasSize(box) ? box : null
  const limit = row.getBoundingClientRect()
  const seen = {
    left: Math.max(box.left, limit.left),
    top: Math.max(box.top, limit.top),
    right: Math.min(box.right, limit.right),
    bottom: Math.min(box.bottom, limit.bottom),
  }
  return hasSize(seen) ? seen : null
}

function hasSize({ left, top, right, bottom }: Box): boolean {
  return right - left > 2 && bottom - top > 2
}

export function textBoxes(
  root: Element,
  isSkipped: (element: Element) => boolean,
) {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  const range = document.createRange()
  const boxes: Box[] = []
  while (walker.nextNode()) {
    const parent = walker.currentNode.parentElement
    if (!parent || !walker.currentNode.nodeValue?.trim() || isSkipped(parent)) {
      continue
    }
    range.selectNodeContents(walker.currentNode)
    const before = parent.matches('ol > li') ? NUMBER_ROOM : 0
    for (const { left, top, right, bottom } of range.getClientRects()) {
      const box = clipped(parent, { left: left - before, top, right, bottom })
      if (box) boxes.push(box)
    }
  }
  return boxes
}

export function drawingBoxes(
  root: Element,
  isSkipped: (element: Element) => boolean,
) {
  return [...root.querySelectorAll(DRAWINGS)].flatMap((element) => {
    if (isSkipped(element)) return []
    const box = clipped(element, element.getBoundingClientRect())
    return box ? [box] : []
  })
}

export function hasDrawing(element: Element): boolean {
  return element.querySelector(DRAWINGS) !== null
}

export function isWhole(element: Element): boolean {
  return (
    element.matches(`${FACES}, ${ROWS}, ${DRAWINGS}`) ||
    element instanceof SVGElement ||
    element.querySelector(FIELDS) !== null
  )
}

export function boxOf(element: Element): Box | null {
  const inside = isWhole(element)
    ? null
    : joined([
        ...textBoxes(element, () => false),
        ...drawingBoxes(element, () => false),
      ])
  return clipped(element, inside ?? element.getBoundingClientRect())
}

export function framed(element: Element): Box {
  const { left, top, right, bottom } = element.getBoundingClientRect()
  const frame = element.matches('.marker-tabs') ? BAR_FRAME : INK
  return {
    left: left - frame,
    top: top - frame,
    right: right + frame,
    bottom: bottom + frame,
  }
}
