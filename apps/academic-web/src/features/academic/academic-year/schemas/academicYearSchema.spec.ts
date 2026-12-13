import { describe, expect, it } from 'vitest'
import {
  academicYearFormSchema,
  toAcademicYearCreatePayload,
  toAcademicYearUpdatePayload,
} from './academicYearSchema'

describe('academicYearSchema', () => {
  const validValues = {
    name: '2026/2027',
    startYear: 2026,
    isActive: true,
  }

  it('accepts valid academic year form values', () => {
    const parsed = academicYearFormSchema.safeParse(validValues)
    expect(parsed.success).toBe(true)
  })

  it('coerces string startYear input into integer', () => {
    const parsed = academicYearFormSchema.safeParse({
      ...validValues,
      startYear: '2026',
    })
    expect(parsed.success).toBe(true)
    if (parsed.success) {
      expect(parsed.data.startYear).toBe(2026)
    }
  })

  it('rejects empty name and out-of-range startYear', () => {
    const parsed = academicYearFormSchema.safeParse({
      name: '  ',
      startYear: 1800,
      isActive: false,
    })
    expect(parsed.success).toBe(false)
  })

  it('builds create payload with isActive', () => {
    expect(toAcademicYearCreatePayload(validValues)).toEqual({
      name: '2026/2027',
      startYear: 2026,
      isActive: true,
    })
  })

  it('builds update payload omitting isActive', () => {
    const payload = toAcademicYearUpdatePayload(validValues)
    expect(payload).toEqual({
      name: '2026/2027',
      startYear: 2026,
    })
    expect('isActive' in payload).toBe(false)
  })
})
