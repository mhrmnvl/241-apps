import { z } from 'zod'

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

export const curriculumSubjectFieldSchemas = {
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
}
