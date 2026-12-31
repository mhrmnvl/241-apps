// @vitest-environment happy-dom
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { h, reactive } from 'vue'
import {
  arrowEnds,
  expectArrow,
  layOut,
  screen,
  stubScreen,
} from '@/test/arrowLayout'
import ChoiceArrow from './ChoiceArrow.vue'

const state = reactive({ choice: 0, isShown: true })

function mountPart() {
  return mount(
    () =>
      h('section', [
        h('button', { 'aria-pressed': state.choice === 0 }),
        h('button', { 'aria-pressed': state.choice === 1 }),
        state.isShown ? h('p', { class: 'result' }) : null,
        h(ChoiceArrow, {
          choice: state.choice,
          from: '[aria-pressed="true"]',
          to: '.result',
        }),
      ]),
    { attachTo: document.body },
  )
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  Object.assign(state, { choice: 0, isShown: true })
  stubScreen()
  layOut('button', '.result')
})

afterEach(() => {
  document.body.innerHTML = ''
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('ChoiceArrow', () => {
  it('is hidden from a screen reader and moves only after a choice', async () => {
    const wrapper = mountPart()
    await flushPromises()
    const drawing = wrapper.get('.choice-arrow')
    expect(drawing.attributes('aria-hidden')).toBe('true')
    expect(drawing.classes()).not.toContain('choice-arrow--new')
    expectArrow(wrapper, 0)
    state.choice = 1
    await flushPromises()
    expect(drawing.classes()).toContain('choice-arrow--new')
    expectArrow(wrapper, 1)
  })

  it('follows a changed size and stops when it leaves the page', async () => {
    const wrapper = mountPart()
    await flushPromises()
    const { startX } = arrowEnds(wrapper)
    layOut('button', '.result', 50)
    screen.resize()
    await flushPromises()
    expect(arrowEnds(wrapper).startX).toBeCloseTo(startX + 50, 0)
    wrapper.unmount()
    vi.mocked(Element.prototype.getBoundingClientRect).mockClear()
    screen.resize()
    await flushPromises()
    expect(Element.prototype.getBoundingClientRect).not.toHaveBeenCalled()
  })

  it('brings a newly chosen option into view, and leaves a row alone that was slid', async () => {
    const wrapper = mountPart()
    await flushPromises()
    const row = wrapper.get('section').element
    row.classList.add('sliding-row')
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(
      function (this: Element) {
        return this === row
          ? new DOMRect(0, 0, 300, 50)
          : new DOMRect(340, 0, 100, 40)
      },
    )
    screen.resize()
    await flushPromises()
    expect(row.scrollLeft).toBe(0)
    state.choice = 1
    await flushPromises()
    expect(row.scrollLeft).toBe(140)
  })

  it('measures nothing far from the screen and draws once it comes near', async () => {
    screen.isNear = false
    const wrapper = mountPart()
    const measured = vi.mocked(Element.prototype.getBoundingClientRect)
    await flushPromises()
    screen.resize()
    state.choice = 1
    await flushPromises()
    expect(measured).not.toHaveBeenCalled()
    screen.come(true)
    await flushPromises()
    expectArrow(wrapper, 1)
    measured.mockClear()
    screen.come(false)
    screen.come(true)
    await flushPromises()
    expect(measured).not.toHaveBeenCalled()
  })

  it('measures and draws the arrows of several parts one frame at a time', async () => {
    const turns: (() => void)[] = []
    vi.stubGlobal('requestAnimationFrame', (work: () => void) =>
      turns.push(work),
    )
    const wrappers = [mountPart(), mountPart()]
    const drawn = () =>
      wrappers.filter((one) => one.find('.choice-arrow-line').exists()).length
    const counts: number[] = []
    for (let frame = 0; frame < 5; frame += 1) {
      await flushPromises()
      counts.push(drawn())
      turns.shift()?.()
    }
    expect(counts).toEqual([0, 0, 0, 1, 2])
  })

  it('draws nothing without a result', async () => {
    state.isShown = false
    const wrapper = mountPart()
    await flushPromises()
    expect(wrapper.find('.choice-arrow-line').exists()).toBe(false)
  })
})
