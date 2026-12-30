// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { monthDays } from '../utils/monthDays'
import LandingCalendarNote from './LandingCalendarNote.vue'

function isShown(year: number, month: number, selected: string) {
  return mount(LandingCalendarNote, {
    props: { days: monthDays(year, month), selected },
  })
    .find('.calendar-note')
    .exists()
}

describe('the note beside the chosen day', () => {
  it('points at a day of the last week that has room beside it', () => {
    expect(isShown(2026, 12, '2026-12-29')).toBe(true)
  })

  it('stays away when it would point at nothing or has no room', () => {
    expect(isShown(2026, 12, '2026-12-15')).toBe(false)
    expect(isShown(2027, 1, '2026-12-29')).toBe(false)
    expect(isShown(2026, 10, '2026-10-30')).toBe(false)
    expect(isShown(2027, 2, '2027-02-28')).toBe(false)
  })
})
