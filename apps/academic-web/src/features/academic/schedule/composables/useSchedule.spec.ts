import { describe, expect, it } from 'vitest'
import { resolveScheduleAffordance } from './useSchedule'

describe('resolveScheduleAffordance', () => {
  it('gives a holder of schedules.read-own their own schedule', () => {
    expect(resolveScheduleAffordance(['schedules.read-own'])).toEqual({
      ownSchedule: true,
      classroomPicker: false,
    })
  })

  it('gives an administrator the classroom picker', () => {
    expect(
      resolveScheduleAffordance(['schedules.read', 'schedules.update']),
    ).toEqual({
      ownSchedule: false,
      classroomPicker: true,
    })
  })

  it('prefers own schedule when a person holds both', () => {
    expect(
      resolveScheduleAffordance([
        'schedules.read-own',
        'schedules.read',
        'schedules.update',
      ]),
    ).toEqual({ ownSchedule: true, classroomPicker: false })
  })

  it('gives nothing to a holder of neither', () => {
    expect(resolveScheduleAffordance(['students.read'])).toEqual({
      ownSchedule: false,
      classroomPicker: false,
    })
  })
})
