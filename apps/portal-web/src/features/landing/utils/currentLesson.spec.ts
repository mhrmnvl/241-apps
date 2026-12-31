import { describe, expect, it } from 'vitest'
import { SAMPLE_TIMETABLE } from '@/test/academicParts'
import { currentLesson } from './currentLesson'

describe('currentLesson', () => {
  const lessons = SAMPLE_TIMETABLE[0]?.days[0]?.slots ?? []

  it.each([
    ['07:14', -1],
    ['07:15', 0],
    ['07:59', 0],
    ['08:00', 1],
    ['09:59', 3],
    ['10:00', -1],
  ])('at %s it is lesson %i', (clock, index) => {
    expect(currentLesson(lessons, clock)).toBe(index)
  })
})
