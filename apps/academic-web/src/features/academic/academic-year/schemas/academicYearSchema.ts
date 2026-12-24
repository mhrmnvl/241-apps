import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { z } from 'zod'
import type {
  AcademicYear,
  CreateAcademicYearPayload,
  UpdateAcademicYearPayload,
} from '../types'

const CURRENT_YEAR = currentYearWib()

export function initialAcademicYearFormValues(
  data?: AcademicYear | null,
): AcademicYearFormValues {
  return data
    ? {
        name: data.name,
        startYear: data.startYear,
        isActive: data.isActive,
      }
    : {
        name: '',
        startYear: CURRENT_YEAR,
        isActive: true,
      }
}

function parseStartYear(value: unknown): unknown {
  if (value === '' || value === null || value === undefined) return undefined
  if (typeof value === 'string') {
    const trimmed = value.trim()
    if (trimmed === '') return undefined
    const parsed = Number(trimmed)
    return Number.isNaN(parsed) ? value : parsed
  }
  return value
}

export const academicYearFormSchema = z.object({
  name: z
    .string({ error: 'Nama tahun ajaran wajib diisi.' })
    .trim()
    .min(1, 'Nama tahun ajaran wajib diisi.')
    .min(3, 'Nama tahun ajaran minimal 3 karakter.')
    .max(50, 'Nama tahun ajaran maksimal 50 karakter.'),
  startYear: z.preprocess(
    parseStartYear,
    z
      .number({
        error: (issue) =>
          issue.input === undefined
            ? 'Tahun dimulai wajib diisi.'
            : 'Tahun dimulai harus berupa angka.',
      })
      .int('Tahun dimulai harus berupa bilangan bulat.')
      .min(1900, 'Tahun dimulai tidak boleh kurang dari 1900.')
      .max(2999, 'Tahun dimulai tidak boleh lebih dari 2999.'),
  ),
  isActive: z.boolean().default(true),
})

export type AcademicYearFormValues = z.output<typeof academicYearFormSchema>

export function toAcademicYearCreatePayload(
  values: AcademicYearFormValues,
): CreateAcademicYearPayload {
  return {
    name: values.name.trim(),
    startYear: values.startYear,
    isActive: values.isActive,
  }
}

export function toAcademicYearUpdatePayload(
  values: AcademicYearFormValues,
): UpdateAcademicYearPayload {
  return {
    name: values.name.trim(),
    startYear: values.startYear,
  }
}
