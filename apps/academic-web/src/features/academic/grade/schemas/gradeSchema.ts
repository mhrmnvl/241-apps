import { z } from 'zod'
import type { CreateGradePayload, Grade, UpdateGradePayload } from '../types'

function parseLevel(value: unknown): unknown {
  if (value === '' || value === null || value === undefined) return undefined
  if (typeof value === 'string') {
    const trimmed = value.trim()
    if (trimmed === '') return undefined
    const parsed = Number(trimmed)
    return Number.isNaN(parsed) ? value : parsed
  }
  return value
}

export const gradeFormSchema = z.object({
  level: z.preprocess(
    parseLevel,
    z
      .number({
        error: (issue) =>
          issue.input === undefined
            ? 'Tingkat wajib diisi.'
            : 'Tingkat harus berupa angka.',
      })
      .int('Tingkat harus berupa bilangan bulat.')
      .min(1, 'Tingkat harus antara 1 dan 15.')
      .max(15, 'Tingkat harus antara 1 dan 15.'),
  ),
  name: z
    .string({ error: 'Nama tingkat wajib diisi.' })
    .trim()
    .min(1, 'Nama tingkat wajib diisi.'),
  isActive: z.boolean().default(true),
})

export type GradeFormValues = z.output<typeof gradeFormSchema>

export function initialGradeFormValues(data?: Grade | null): GradeFormValues {
  return data
    ? {
        level: data.level,
        name: data.name,
        isActive: data.isActive,
      }
    : {
        level: 1,
        name: '',
        isActive: true,
      }
}

export function toGradeCreatePayload(
  values: GradeFormValues,
): CreateGradePayload {
  return {
    level: values.level,
    name: values.name.trim(),
    isActive: values.isActive,
  }
}

export function toGradeUpdatePayload(
  values: GradeFormValues,
): UpdateGradePayload {
  return {
    level: values.level,
    name: values.name.trim(),
    isActive: values.isActive,
  }
}
