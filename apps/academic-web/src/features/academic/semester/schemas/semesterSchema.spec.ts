import { describe, expect, it } from 'vitest'
import {
  semesterFormSchema,
  toSemesterCreatePayload,
  toSemesterUpdatePayload,
} from './semesterSchema'

describe('semesterSchema', () => {
  const validValues = {
    academicYearId: 'ay-1',
    typeId: 'type-odd',
    startDate: '2026-07-13',
    endDate: '2026-12-19',
  }

  it('accepts valid semester form values', () => {
    const parsed = semesterFormSchema.safeParse(validValues)
    expect(parsed.success).toBe(true)
  })

  it('rejects missing required fields with Indonesian validation messages', () => {
    const parsed = semesterFormSchema.safeParse({
      academicYearId: '',
      typeId: '',
      startDate: '',
      endDate: '',
    })
    expect(parsed.success).toBe(false)
    if (!parsed.success) {
      const messages = parsed.error.issues.map((issue) => issue.message)
      expect(messages).toContain('Tahun Ajaran wajib dipilih.')
      expect(messages).toContain('Semester wajib dipilih.')
      expect(messages).toContain('Tanggal mulai wajib dipilih.')
      expect(messages).toContain('Tanggal selesai wajib dipilih.')
    }
  })

  it('rejects endDate earlier than or equal to startDate', () => {
    for (const endDate of ['2026-07-12', '2026-07-13']) {
      const parsed = semesterFormSchema.safeParse({
        ...validValues,
        endDate,
      })
      expect(parsed.success).toBe(false)
      if (!parsed.success) {
        expect(parsed.error.issues[0]?.path).toEqual(['endDate'])
        expect(parsed.error.issues[0]?.message).toBe(
          'Tanggal selesai harus setelah tanggal mulai.',
        )
      }
    }
  })

  it('builds create payload with trimmed date fields', () => {
    expect(toSemesterCreatePayload(validValues)).toEqual({
      academicYearId: 'ay-1',
      typeId: 'type-odd',
      startDate: '2026-07-13',
      endDate: '2026-12-19',
    })
  })

  it('builds update payload with only allowed UpdateSemesterInput keys and never includes isActive', () => {
    const withExtra = {
      ...validValues,
      isActive: true,
    }
    const payload = toSemesterUpdatePayload(withExtra)

    expect(payload).toEqual({
      academicYearId: 'ay-1',
      typeId: 'type-odd',
      startDate: '2026-07-13',
      endDate: '2026-12-19',
    })
    expect(Object.keys(payload).sort()).toEqual([
      'academicYearId',
      'endDate',
      'startDate',
      'typeId',
    ])
    expect('isActive' in payload).toBe(false)
  })
})
