import { describe, expect, it } from 'vitest'
import {
  curriculumSubjectFormSchema,
  initialCurriculumSubjectFormValues,
  toCurriculumSubjectUpdatePayload,
} from './curriculumSubjectSchema'

describe('curriculumSubjectFormSchema', () => {
  it('accepts valid integer hoursPerWeek (1..10) and passingScore (0..100)', () => {
    const parsed = curriculumSubjectFormSchema.parse({
      subjectId: 'sub-1',
      hoursPerWeek: '4',
      passingScore: '75',
    })

    expect(parsed).toEqual({
      subjectId: 'sub-1',
      hoursPerWeek: 4,
      passingScore: 75,
    })
    expect(toCurriculumSubjectUpdatePayload('cur-1', parsed)).toEqual({
      curriculumId: 'cur-1',
      subjectId: 'sub-1',
      hoursPerWeek: 4,
      passingScore: 75,
    })
  })

  it('rejects out-of-range or decimal hoursPerWeek and passingScore', () => {
    expect(
      curriculumSubjectFormSchema.safeParse({
        subjectId: '',
        hoursPerWeek: 2,
        passingScore: 70,
      }).success,
    ).toBe(false)
    expect(
      curriculumSubjectFormSchema.safeParse({
        subjectId: 'sub-1',
        hoursPerWeek: 0,
        passingScore: 70,
      }).success,
    ).toBe(false)
    expect(
      curriculumSubjectFormSchema.safeParse({
        subjectId: 'sub-1',
        hoursPerWeek: 11,
        passingScore: 70,
      }).success,
    ).toBe(false)
    expect(
      curriculumSubjectFormSchema.safeParse({
        subjectId: 'sub-1',
        hoursPerWeek: 2.5,
        passingScore: 70,
      }).success,
    ).toBe(false)
    expect(
      curriculumSubjectFormSchema.safeParse({
        subjectId: 'sub-1',
        hoursPerWeek: 2,
        passingScore: -1,
      }).success,
    ).toBe(false)
    expect(
      curriculumSubjectFormSchema.safeParse({
        subjectId: 'sub-1',
        hoursPerWeek: 2,
        passingScore: 101,
      }).success,
    ).toBe(false)
    expect(
      curriculumSubjectFormSchema.safeParse({
        subjectId: 'sub-1',
        hoursPerWeek: 2,
        passingScore: 72.5,
      }).success,
    ).toBe(false)
  })

  it('provides default initial values when no edit data is passed', () => {
    expect(initialCurriculumSubjectFormValues()).toEqual({
      subjectId: '',
      hoursPerWeek: 2,
      passingScore: 70,
    })
  })
})
