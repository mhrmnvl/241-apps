import { describe, expect, it } from 'vitest'
import { findArrow, type Arrow, type ArrowScene } from './arrowPath'
import { bowOf, gapTo, type Box, type Point } from './arrowShape'

const BOUNDS = box(0, 0, 800, 600)
const FRAME = box(100, 100, 600, 60)

function box(left: number, top: number, width: number, height: number): Box {
  return { left, top, right: left + width, bottom: top + height }
}

function draw(scene: Partial<ArrowScene> & Pick<ArrowScene, 'from' | 'to'>) {
  return findArrow({ bounds: BOUNDS, walls: [], faces: [], ...scene })
}

function numbersOf(path: string | undefined): Point[] {
  const numbers = (path?.match(/-?[\d.]+/g) ?? []).map(Number)
  return numbers.flatMap((x, index) =>
    index % 2 === 0 ? [{ x, y: numbers[index + 1] ?? 0 }] : [],
  )
}

function along(arrow: Arrow | null): Point[] {
  const [a, b, c, d] = numbersOf(arrow?.line)
  if (!a || !b || !c || !d) throw new Error('No arrow is drawn')
  return Array.from({ length: 61 }, (_, index) => {
    const share = index / 60
    const rest = 1 - share
    const at = (one: number, two: number, three: number, four: number) =>
      rest ** 3 * one +
      3 * rest ** 2 * share * two +
      3 * rest * share ** 2 * three +
      share ** 3 * four
    return { x: at(a.x, b.x, c.x, d.x), y: at(a.y, b.y, c.y, d.y) }
  })
}

function turnsOf(points: Point[]): number[] {
  const angles = points
    .slice(1)
    .map((point, index) =>
      Math.atan2(
        point.y - (points[index]?.y ?? 0),
        point.x - (points[index]?.x ?? 0),
      ),
    )
  return angles.slice(1).map((angle, index) => {
    const turn = angle - (angles[index] ?? 0)
    return Math.atan2(Math.sin(turn), Math.cos(turn))
  })
}

describe('findArrow', () => {
  it.each([
    ['right', box(500, 200, 150, 60), { x: 490, y: 230 }],
    ['left', box(100, 200, 100, 50), { x: 210, y: 225 }],
    ['above', box(380, 60, 100, 50), { x: 430, y: 120 }],
    ['below', box(380, 400, 100, 50), { x: 430, y: 390 }],
  ])('ends ten pixels before a result that lies %s', (_, to, end) => {
    const from = box(300, 200, 80, 40)
    expect(draw({ from, to })?.end).toEqual(end)
  })

  it.each([
    ['beside', box(100, 100, 120, 40), box(500, 100, 150, 40), []],
    ['below', box(300, 60, 120, 40), box(300, 400, 120, 40), []],
    [
      'behind a wall',
      box(100, 100, 120, 40),
      box(500, 100, 150, 40),
      [box(330, 60, 40, 100)],
    ],
  ])(
    'is one free, bent and smooth stroke to a result %s',
    (_, from, to, walls) => {
      const points = along(draw({ from, to, walls }))
      const bends = turnsOf(points).filter((turn) => Math.abs(turn) > 0.002)
      const changes = bends.filter(
        (turn, index) =>
          index > 0 && Math.sign(turn) !== Math.sign(bends[index - 1] ?? 0),
      )
      expect(changes.length).toBeLessThan(2)
      expect(Math.max(...bends.map(Math.abs))).toBeLessThan(0.3)
      expect(bowOf(points)).toBeGreaterThan(0.07)
      for (const wall of walls) {
        for (const point of points) {
          expect(gapTo(wall, point)).toBeGreaterThan(14)
        }
      }
    },
  )

  it('starts outside of the frame, beside the chosen option', () => {
    for (const left of [110, 360, 620]) {
      const option = box(left, 105, 60, 50)
      const arrow = draw({ from: FRAME, option, to: box(200, 300, 400, 200) })
      expect(arrow?.start.y).toBe(168)
      expect(gapTo(option, arrow?.start ?? { x: 0, y: 0 })).toBeLessThan(14)
    }
  })

  it('gives the head the direction of the last part of the line', () => {
    const arrow = draw({
      from: box(100, 100, 120, 40),
      to: box(500, 300, 150, 60),
    })
    const [one, tip, other] = numbersOf(arrow?.head)
    const [near, last] = along(arrow).slice(-2)
    if (!one || !tip || !other || !near || !last) throw new Error('No head')
    const head = Math.atan2(
      tip.y - (one.y + other.y) / 2,
      tip.x - (one.x + other.x) / 2,
    )
    expect(head).toBeCloseTo(Math.atan2(last.y - near.y, last.x - near.x), 1)
  })

  it('draws nothing when the way is closed, too short or without a size', () => {
    const from = box(100, 100, 120, 40)
    const to = box(500, 100, 150, 40)
    const closed = box(300, -20, 60, 700)
    const nothing = box(0, 0, 0, 0)
    expect(draw({ from, to, walls: [closed] })).toBeNull()
    expect(draw({ from, to, faces: [closed] })).toBeNull()
    expect(draw({ from, to: box(0, 146, 800, 454) })).toBeNull()
    expect(draw({ from: nothing, to: nothing, bounds: nothing })).toBeNull()
  })
})

describe('where the tip lands', () => {
  const to = box(200, 300, 200, 20)

  function endsOf(kind: 'text' | 'face' | 'group') {
    const arrows = [110, 620].map((left) =>
      draw({
        from: FRAME,
        option: box(left, 105, 60, 50),
        to,
        result: { kind, options: FRAME },
      }),
    )
    expect(arrows[0]?.end).toEqual(arrows[1]?.end)
    return { end: arrows[0]?.end, bracket: arrows[0]?.bracket }
  }

  it('is the same for every option: the end of a text, the side of a face', () => {
    expect(endsOf('text')).toEqual({ end: { x: 410, y: 310 }, bracket: '' })
    expect(endsOf('face')).toEqual({ end: { x: 300, y: 290 }, bracket: '' })
  })

  it('is the point of a bracket that embraces several things', () => {
    const { end, bracket } = endsOf('group')
    const points = numbersOf(bracket)
    expect(end?.x).toBe(300)
    expect(points.at(0)?.x).toBeCloseTo(200, 0)
    expect(points.at(-1)?.x).toBeCloseTo(400, 0)
    expect(Math.max(...points.map(({ y }) => y))).toBeLessThan(300)
    expect(Math.min(...points.map(({ y }) => y))).toBeGreaterThan(end?.y ?? 0)
  })

  it('is the frame of a result, beside that result', () => {
    const arrow = draw({
      from: box(60, 60, 100, 40),
      to: box(300, 200, 400, 300),
      result: { kind: 'framed', at: box(320, 420, 60, 40) },
    })
    expect(arrow?.end).toEqual({ x: 290, y: 440 })
  })
})
