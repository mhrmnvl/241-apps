// @vitest-environment happy-dom
import { CalendarDate } from '@internationalized/date'
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { Calendar } from '.'

async function open(
  minValue = new CalendarDate(2020, 3, 10),
  maxValue = new CalendarDate(2026, 12, 26),
) {
  const wrapper = mount(Calendar, {
    props: {
      placeholder: new CalendarDate(2026, 12, 26),
      minValue,
      maxValue,
    },
    attachTo: document.body,
  })
  await flushPromises()
  const button = (label: string) =>
    wrapper.findAll('button').find((item) => item.text() === label)
  return { wrapper, button }
}

describe('Calendar', () => {
  it('shows the days and months in Indonesian', async () => {
    const { wrapper, button } = await open()
    expect(button('Desember')).toBeDefined()
    expect(
      wrapper
        .findAll('[data-slot=calendar-head-cell]')
        .map((cell) => cell.text()),
    ).toContain('J')
    wrapper.unmount()
  })

  it('goes from year to month to day and closes what is out of range', async () => {
    const { wrapper, button } = await open()
    await button('2026')?.trigger('click')
    expect(wrapper.text()).toContain('2016 – 2027')
    expect(button('2019')?.attributes('disabled')).toBeDefined()
    expect(button('2027')?.attributes('disabled')).toBeDefined()
    await button('2020')?.trigger('click')
    expect(button('Feb')?.attributes('disabled')).toBeDefined()
    expect(button('Mar')?.attributes('disabled')).toBeUndefined()
    await button('Mar')?.trigger('click')
    expect(button('Maret')).toBeDefined()
    expect(button('2020')).toBeDefined()
    wrapper.unmount()
  })

  it('pages back to a range that ended years ago', async () => {
    const { wrapper, button } = await open(
      new CalendarDate(1940, 1, 1),
      new CalendarDate(2011, 12, 26),
    )
    await button('2026')?.trigger('click')
    const back = wrapper.get('button[aria-label=Sebelumnya]')
    for (const _page of [1, 2, 3]) await back.trigger('click')
    expect(wrapper.text()).toContain('1980 – 1991')
    wrapper.unmount()
  })
})
