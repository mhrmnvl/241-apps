import { describe, expect, it } from 'vitest'
import { schoolMetrics } from './schoolMetrics'

describe('schoolMetrics', () => {
  it('leaves out figures that are zero or unknown', () => {
    expect(schoolMetrics({ student: null, employee: null })).toEqual([])
    const [students, ...others] = schoolMetrics({
      student: { activeStudentCount: 186, graduatedStudentCount: 0 },
      employee: {
        teacherCount: 0,
        staffCount: 3,
        totalEmployees: 3,
        leadership: [],
      },
    })
    expect(students).toMatchObject({ id: 'students', value: 186 })
    expect(others).toEqual([])
  })
})
