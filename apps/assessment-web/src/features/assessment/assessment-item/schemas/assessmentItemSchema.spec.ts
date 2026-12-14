import { describe, expect, it } from 'vitest'
import { assessmentItemSchema } from './assessmentItemSchema'

describe('assessmentItemSchema', () => {
  it('validates valid assessment item payload and rejects out-of-range scores', () => {
    const valid = assessmentItemSchema.safeParse({
      gradeId: 'g-1',
      classroomId: 'c-1',
      subjectId: 's-1',
      name: 'Ulangan Harian 1',
      type: 'DAILY',
      weight: 1,
      maxScore: 100,
      material: 'Bab 1',
      kktp: 75,
      assessmentDate: '2026-12-14',
    })
    expect(valid.success).toBe(true)

    const invalid = assessmentItemSchema.safeParse({
      gradeId: 'g-1',
      classroomId: 'c-1',
      subjectId: 's-1',
      name: '',
      type: 'DAILY',
      weight: 1,
      maxScore: 120,
      material: '',
      kktp: 75.5,
      assessmentDate: '',
    })
    expect(invalid.success).toBe(false)
  })
})
