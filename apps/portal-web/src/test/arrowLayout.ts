import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { expect, vi } from 'vitest'

const PART = 'article, section, [data-slot="card"]'
const BAR = '.sliding-row'
const FRAME =
  '.atom-grid, .book-shelf, .calendar-grid, .campus-map, .clubs-list, .graduates-interests, .journey-road, .shelf, .structure-levels, .vision-gate, .visit-choices, .works-board'
const START_GAP = 12
const TIP_GAP = 10
const BRACKET_GAP = 50
const RESULT = { left: 300, top: 400, width: 200, height: 100 }
const WIDE_STEP = 60
const NARROW_STEP = 28
const MANY = 15
const OPTION_WIDTH = 24

function rect(left: number, top: number, width: number, height: number) {
  return new DOMRect(left, top, width, height)
}

let step = WIDE_STEP

const resized = new Set<() => void>()
const entered = new Set<(isNear: boolean) => void>()

export const screen = {
  isNear: true,
  resize: () => resized.forEach((tell) => tell()),
  come(isNear: boolean) {
    screen.isNear = isNear
    entered.forEach((tell) => tell(isNear))
  },
}

export function stubScreen() {
  screen.isNear = true
  resized.clear()
  entered.clear()
  vi.stubGlobal('requestAnimationFrame', (work: () => void) => {
    queueMicrotask(work)
    return 0
  })
  vi.stubGlobal(
    'ResizeObserver',
    class {
      constructor(private readonly tell: () => void) {}
      observe(element: Element) {
        if (element === document.documentElement) queueMicrotask(this.tell)
        else resized.add(this.tell)
      }
      disconnect() {
        resized.delete(this.tell)
      }
    },
  )
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      private readonly tell: (isNear: boolean) => void
      constructor(entries: (list: { isIntersecting: boolean }[]) => void) {
        this.tell = (isIntersecting) => entries([{ isIntersecting }])
      }
      observe() {
        entered.add(this.tell)
        queueMicrotask(() => this.tell(screen.isNear))
      }
      disconnect() {
        entered.delete(this.tell)
      }
    },
  )
}

stubScreen()

export function layOut(options: string, result: string, shift = 0) {
  vi.spyOn(document.documentElement, 'clientWidth', 'get').mockReturnValue(1000)
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(
    function (this: Element) {
      if (this.matches(options)) {
        const all = [...document.querySelectorAll(options)]
        const place = all.indexOf(this)
        step = all.length > MANY ? NARROW_STEP : WIDE_STEP
        return rect(20 + shift + place * step, 100, OPTION_WIDTH, 40)
      }
      if (this.matches(result)) {
        return rect(RESULT.left, RESULT.top, RESULT.width, RESULT.height)
      }
      const isResultFrame = this.matches(FRAME) && this.querySelector(result)
      if (isResultFrame) {
        return rect(RESULT.left, RESULT.top, RESULT.width, RESULT.height)
      }
      if (this.matches(`${BAR}, ${FRAME}`)) return rect(0, 90, 1000, 60)
      if (this.matches(PART) && this.querySelector('.choice-arrow'))
        return rect(0, 0, 1000, 800)
      return rect(0, 0, 0, 0)
    },
  )
}

export function arrowEnds(wrapper: VueWrapper) {
  const line = wrapper.find('.choice-arrow-line')
  const path = line.exists() ? (line.attributes('d') ?? '') : ''
  const numbers = (path.match(/-?[\d.]+/g) ?? []).map(Number)
  const [startX = NaN] = numbers
  const [endX = NaN, endY = NaN] = numbers.slice(-2)
  return { startX, endX, endY }
}

export function expectArrow(wrapper: VueWrapper, place: number) {
  const { startX, endX, endY } = arrowEnds(wrapper)
  const left = 20 + place * step
  expect(startX).toBeGreaterThanOrEqual(left - START_GAP)
  expect(startX).toBeLessThanOrEqual(left + OPTION_WIDTH + START_GAP)
  const gapX = Math.max(
    RESULT.left - endX,
    0,
    endX - RESULT.left - RESULT.width,
  )
  const gapY = Math.max(RESULT.top - endY, 0, endY - RESULT.top - RESULT.height)
  const hasBracket = wrapper.find('.choice-arrow-bracket').exists()
  expect(gapX + gapY).toBeCloseTo(hasBracket ? BRACKET_GAP : TIP_GAP, 0)
}

export async function expectArrowForEach(
  wrapper: VueWrapper,
  options: string,
  event = 'click',
) {
  const count = wrapper.findAll(options).length
  expect(count).toBeGreaterThan(1)
  const tips = new Set<string>()
  for (let place = 0; place < count; place += 1) {
    await wrapper.findAll(options)[place]?.trigger(event, { button: 0 })
    await flushPromises()
    expectArrow(wrapper, place)
    const { endX, endY } = arrowEnds(wrapper)
    tips.add(`${endX} ${endY}`)
  }
  expect([...tips]).toHaveLength(1)
}
