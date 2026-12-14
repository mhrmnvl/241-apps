import { z } from 'zod'
import type {
  CurriculumSubject,
  UpdateCurriculumSubjectPayload,
} from '../types'

export const DEFAULT_PASSING_SCORE = 70
export const DEFAULT_HOURS_PER_WEEK = 2

function parseInteger(value: unknown): unknown {
  if (value === '' || value === null || value === undefined) return undefined
  if (typeof value === 'string') {
    const trimmed = value.trim()
    if (trimmed === '') return undefined
    const parsed = Number(trimmed)
    return Number.isNaN(parsed) ? value : parsed
  }
  return value
}

export const curriculumSubjectFormSchema = z.object({
  subjectId: z
    .string({ error: 'Mata pelajaran wajib dipilih.' })
    .min(1, 'Mata pelajaran wajib dipilih.'),
  hoursPerWeek: z.preprocess(
    parseInteger,
    z
      .number({
        error: (issue) =>
          issue.input === undefined
            ? 'Jam per minggu wajib diisi.'
            : 'Jam per minggu harus berupa angka.',
      })
      .int('Jam per minggu harus bilangan bulat.')
      .min(1, 'Minimal 1 jam per minggu.')
      .max(10, 'Maksimal 10 jam per minggu.'),
  ),
  passingScore: z.preprocess(
    parseInteger,
    z
      .number({
        error: (issue) =>
          issue.input === undefined
            ? 'KKM wajib diisi.'
            : 'KKM harus berupa angka.',
      })
      .int('KKM harus bilangan bulat.')
      .min(0, 'KKM minimal 0.')
      .max(100, 'KKM maksimal 100.'),
  ),
})

export type CurriculumSubjectFormValues = z.output<
  typeof curriculumSubjectFormSchema
>

export function initialCurriculumSubjectFormValues(
  data?: CurriculumSubject | null,
): CurriculumSubjectFormValues {
  return data
    ? {
        subjectId: data.subjectId,
        hoursPerWeek: data.hoursPerWeek,
        passingScore: data.passingScore,
      }
    : {
        subjectId: '',
        hoursPerWeek: DEFAULT_HOURS_PER_WEEK,
        passingScore: DEFAULT_PASSING_SCORE,
      }
}

export function toCurriculumSubjectUpdatePayload(
  curriculumId: string,
  values: CurriculumSubjectFormValues,
): UpdateCurriculumSubjectPayload {
  return {
    curriculumId,
    subjectId: values.subjectId,
    hoursPerWeek: values.hoursPerWeek,
    passingScore: values.passingScore,
  }
}
