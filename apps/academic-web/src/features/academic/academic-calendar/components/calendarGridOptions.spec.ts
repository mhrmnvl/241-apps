import { describe, expect, it } from 'vitest'
import type { CalendarEventData } from '../types'
import { holidayTheme, mapEventsForEventCalendar } from './calendarGridOptions'

const event = {
  id: 'evt-1',
  title: 'Libur Semester',
  startDate: '2026-12-21T00:00:00.000Z',
  endDate: '2026-12-31T00:00:00.000Z',
} as CalendarEventData

describe('mapEventsForEventCalendar', () => {
  it('maps an event to an all-day block whose end date is exclusive', () => {
    const [mapped] = mapEventsForEventCalendar([event])

    expect(mapped).toMatchObject({
      id: 'evt-1',
      title: 'Libur Semester',
      start: '2026-12-21',
      end: '2027-01-01',
      allDay: true,
      textColor: 'var(--primary-foreground)',
      classNames: ['ec-cal-custom'],
    })
    expect(mapped?.backgroundColor).toMatch(/^var\(--/)
  })
})

describe('holidayTheme', () => {
  const base = {
    calendar: 'ec',
    weekdays: [
      'ec-sun',
      'ec-mon',
      'ec-tue',
      'ec-wed',
      'ec-thu',
      'ec-fri',
      'ec-sat',
    ],
  }

  it('adds the holiday class to the configured weekly holidays only', () => {
    const themed = holidayTheme([0, 5])(base)

    expect(themed.weekdays).toEqual([
      'ec-sun ec-holiday',
      'ec-mon',
      'ec-tue',
      'ec-wed',
      'ec-thu',
      'ec-fri ec-holiday',
      'ec-sat',
    ])
    expect(themed.calendar).toBe('ec')
  })

  it('keeps the weekday classes when there are no weekly holidays', () => {
    expect(holidayTheme([])(base).weekdays).toEqual(base.weekdays)
  })
})
