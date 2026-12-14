import { describe, expect, it } from 'vitest'
import {
  gradeFormSchema,
  initialGradeFormValues,
  toGradeCreatePayload,
  toGradeUpdatePayload,
} from './gradeSchema'

describe('gradeFormSchema', () => {
  it('accepts valid grade input including numeric string level', () => {
    const parsed = gradeFormSchema.parse({
      level: '7',
      name: '  Kelas VII  ',
      isActive: true,
    })

    expect(parsed).toEqual({
      level: 7,
      name: 'Kelas VII',
      isActive: true,
    })
    expect(toGradeCreatePayload(parsed)).toEqual({
      level: 7,
      name: 'Kelas VII',
      isActive: true,
    })
    expect(toGradeUpdatePayload(parsed)).toEqual({
      level: 7,
      name: 'Kelas VII',
      isActive: true,
    })
  })

  it('rejects out-of-range, non-integer, or empty level and blank name', () => {
    expect(
      gradeFormSchema.safeParse({ level: 0, name: 'VII', isActive: true })
        .success,
    ).toBe(false)
    expect(
      gradeFormSchema.safeParse({ level: 16, name: 'VII', isActive: true })
        .success,
    ).toBe(false)
    expect(
      gradeFormSchema.safeParse({ level: 7.5, name: 'VII', isActive: true })
        .success,
    ).toBe(false)
    expect(
      gradeFormSchema.safeParse({ level: '', name: 'VII', isActive: true })
        .success,
    ).toBe(false)
    expect(
      gradeFormSchema.safeParse({ level: 7, name: '   ', isActive: true })
        .success,
    ).toBe(false)
  })

  it('builds initial values for create and edit modes', () => {
    expect(initialGradeFormValues()).toEqual({
      level: 1,
      name: '',
      isActive: true,
    })
    expect(
      initialGradeFormValues({
        id: 'g-1',
        level: 9,
        name: 'Kelas IX',
        isActive: false,
      }),
    ).toEqual({
      level: 9,
      name: 'Kelas IX',
      isActive: false,
    })
  })
})
