import { describe, expect, it } from 'vitest'
import { SAMPLE_TIMETABLE } from '../data/sampleTimetable'
import { currentLesson } from './currentLesson'

describe('currentLesson', () => {
  const lessons = SAMPLE_TIMETABLE[0]?.lessons ?? []

  it.each([
    ['06:59', -1],
    ['07:00', 0],
    ['07:29', 0],
    ['07:30', 1],
    ['14:04', 6],
    ['14:05', -1],
  ])('at %s it is lesson %i', (clock, index) => {
    expect(currentLesson(lessons, clock)).toBe(index)
  })

  it('has lessons without a gap on every day', () => {
    for (const { lessons: day } of SAMPLE_TIMETABLE) {
      expect(day.every(({ name }) => name !== '')).toBe(true)
      expect(day.slice(1).map(({ start }) => start)).toEqual(
        day.slice(0, -1).map(({ end }) => end),
      )
    }
  })
})
