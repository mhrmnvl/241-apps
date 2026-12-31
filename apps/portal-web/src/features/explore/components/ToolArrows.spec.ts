// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import { expectArrow, expectArrowForEach, layOut } from '@/test/arrowLayout'
import { mountLoaded, SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import AtomCards from './AtomCards.vue'
import CardMaker from './CardMaker.vue'
import DailyChallenge from './DailyChallenge.vue'
import DayCountdown from './DayCountdown.vue'
import FocusTimer from './FocusTimer.vue'
import MemorizationPlanner from './MemorizationPlanner.vue'
import ShapeLab from './ShapeLab.vue'
import UnitConverter from './UnitConverter.vue'

const CHOICES = '.explorer-tabs button'

afterEach(() => {
  document.body.innerHTML = ''
  localStorage.clear()
  vi.restoreAllMocks()
})

describe('the arrow of a tool', () => {
  it.each([
    ['atoms', AtomCards, '.atom-key', '.atom g:last-of-type'],
    ['shapes', ShapeLab, CHOICES, '.shape-paper'],
    ['units', UnitConverter, CHOICES, '.converter > :first-child label'],
    ['memorization', MemorizationPlanner, CHOICES, '.plan-result'],
    ['focus', FocusTimer, CHOICES, '.focus-clock'],
    ['name card', CardMaker, CHOICES, '.name-card'],
  ])('%s: runs for every option', async (_, component, options, result) => {
    layOut(options, result)
    const wrapper = mount(component, {
      attachTo: document.body,
      props: { hasBadge: false },
    })
    await expectArrowForEach(wrapper, options)
  })

  it('runs from every awaited day to its number', async () => {
    vi.spyOn(prayerCalendarApi, 'get').mockResolvedValue(SAMPLE_CALENDAR)
    const wrapper = await mountLoaded(DayCountdown)
    document.body.append(wrapper.element)
    layOut(CHOICES, '.countdown-number')
    const last = wrapper.findAll(CHOICES).at(-1)
    await last?.trigger('click')
    await expectArrowForEach(wrapper, CHOICES)
  })

  it('points at the week only while the challenge is done', async () => {
    layOut('button', '.challenge-week')
    const wrapper = mount(DailyChallenge, { attachTo: document.body })
    expect(wrapper.find('.choice-arrow-line').exists()).toBe(false)
    await wrapper.get('button').trigger('click')
    await flushPromises()
    expectArrow(wrapper, 0)
    await wrapper.get('button').trigger('click')
    await flushPromises()
    expect(wrapper.find('.choice-arrow-line').exists()).toBe(false)
  })
})
