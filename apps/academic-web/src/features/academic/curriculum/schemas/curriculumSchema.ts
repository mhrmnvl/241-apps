import { z } from 'zod'
import type {
  AcademicYearRef,
  CreateCurriculumPayload,
  Curriculum,
  UpdateCurriculumPayload,
} from '../types'

export function resolveCurriculumAcademicYearId(
  years: readonly AcademicYearRef[],
): string {
  const active = years.find((year) => year.isActive)
  return active ? active.id : (years[0]?.id ?? '')
}

export const curriculumFormSchema = z.object({
  academicYearId: z
    .string({ error: 'Tahun ajaran wajib dipilih.' })
    .min(1, 'Tahun ajaran wajib dipilih.'),
  name: z
    .string({ error: 'Nama kurikulum wajib diisi.' })
    .trim()
    .min(1, 'Nama kurikulum wajib diisi.')
    .min(3, 'Nama kurikulum minimal 3 karakter.'),
  isActive: z.boolean().default(true),
})

export type CurriculumFormValues = z.output<typeof curriculumFormSchema>

export function initialCurriculumFormValues(
  data?: Curriculum | null,
  years: readonly AcademicYearRef[] = [],
): CurriculumFormValues {
  return data
    ? {
        academicYearId: data.academicYearId,
        name: data.name,
        isActive: data.isActive,
      }
    : {
        academicYearId: resolveCurriculumAcademicYearId(years),
        name: '',
        isActive: true,
      }
}

export function toCurriculumCreatePayload(
  values: CurriculumFormValues,
): CreateCurriculumPayload {
  return {
    academicYearId: values.academicYearId,
    name: values.name.trim(),
    isActive: values.isActive,
  }
}

export function toCurriculumUpdatePayload(
  values: CurriculumFormValues,
): UpdateCurriculumPayload {
  return {
    academicYearId: values.academicYearId,
    name: values.name.trim(),
    isActive: values.isActive,
  }
}
