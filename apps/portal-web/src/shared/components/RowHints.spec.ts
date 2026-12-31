// @vitest-environment happy-dom
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { h, nextTick } from 'vue'
import RowHints from './RowHints.vue'

function mountRow() {
  return mount(
    () =>
      h('div', { style: 'overflow-x: auto' }, [
        h('button', 'Senin'),
        h(RowHints),
      ]),
    { attachTo: document.body },
  )
}

async function slideTo(row: Element, left: number) {
  vi.spyOn(row, 'scrollLeft', 'get').mockReturnValue(left)
  row.dispatchEvent(new Event('scroll'))
  await nextTick()
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      constructor(private readonly tell: () => void) {}
      observe() {
        this.tell()
      }
      disconnect = vi.fn()
    },
  )
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(300)
  vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(700)
})

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('RowHints', () => {
  it('shows a hint only on a side that hides something', async () => {
    const wrapper = mountRow()
    await nextTick()
    const [before, after] = wrapper.findAll<HTMLElement>('.row-hint')
    const shown = () =>
      [before, after].map((hint) => hint?.element.style.display !== 'none')
    expect(shown()).toEqual([false, true])
    await slideTo(wrapper.element, 200)
    expect(shown()).toEqual([true, true])
    await slideTo(wrapper.element, 400)
    expect(shown()).toEqual([true, false])
  })

  it('shows nothing when everything fits', async () => {
    vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(300)
    const wrapper = mountRow()
    await nextTick()
    for (const hint of wrapper.findAll<HTMLElement>('.row-hint')) {
      expect(hint.element.style.display).toBe('none')
    }
  })

  it('slides on by a press, and stays out of the way of a screen reader', async () => {
    const wrapper = mountRow()
    const slide = vi.fn()
    wrapper.element.scrollBy = slide
    const [before, after] = wrapper.findAll('.row-hint')
    await after?.trigger('click')
    await before?.trigger('click')
    expect(slide.mock.calls).toEqual([[{ left: 210 }], [{ left: -210 }]])
    expect(after?.attributes('aria-hidden')).toBe('true')
  })

  it('brings the focused option into view', () => {
    const wrapper = mountRow()
    const option = wrapper.get('button').element
    option.scrollIntoView = vi.fn()
    option.dispatchEvent(new FocusEvent('focusin', { bubbles: true }))
    expect(option.scrollIntoView).toHaveBeenCalledOnce()
  })
})
