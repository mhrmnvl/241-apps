import { describe, expect, it } from 'vitest'
import {
  curriculumFormSchema,
  initialCurriculumFormValues,
} from './curriculumSchema'

describe('curriculumFormSchema', () => {
  it('accepts valid curriculum input and trims name', () => {
    const parsed = curriculumFormSchema.parse({
      academicYearId: 'ay-1',
      name: '  Kurikulum Merdeka  ',
      isActive: true,
    })

    expect(parsed).toEqual({
      academicYearId: 'ay-1',
      name: 'Kurikulum Merdeka',
      isActive: true,
    })
  })

  it('rejects missing academicYearId or short name', () => {
    expect(
      curriculumFormSchema.safeParse({
        academicYearId: '',
        name: 'Kurikulum Merdeka',
        isActive: true,
      }).success,
    ).toBe(false)
    expect(
      curriculumFormSchema.safeParse({
        academicYearId: 'ay-1',
        name: 'KM',
        isActive: true,
      }).success,
    ).toBe(false)
  })

  it('starts with the active academic year and never with an old one', () => {
    expect(
      initialCurriculumFormValues(null, [
        { id: 'ay-1', name: '2025/2026', isActive: false },
      ]).academicYearId,
    ).toBe('')

    expect(
      initialCurriculumFormValues(null, [
        { id: 'ay-2', name: '2026/2027', isActive: true },
      ]),
    ).toEqual({
      academicYearId: 'ay-2',
      name: '',
      isActive: true,
    })
  })
})
