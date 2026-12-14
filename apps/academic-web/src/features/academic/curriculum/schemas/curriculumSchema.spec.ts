import { describe, expect, it } from 'vitest'
import {
  curriculumFormSchema,
  initialCurriculumFormValues,
  resolveCurriculumAcademicYearId,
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

  it('resolves active academic year first, falling back to first year', () => {
    expect(
      resolveCurriculumAcademicYearId([
        { id: 'ay-1', name: '2025/2026', isActive: false },
        { id: 'ay-2', name: '2026/2027', isActive: true },
      ]),
    ).toBe('ay-2')

    expect(
      resolveCurriculumAcademicYearId([
        { id: 'ay-1', name: '2025/2026', isActive: false },
      ]),
    ).toBe('ay-1')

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
