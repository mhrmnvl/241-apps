import { z } from 'zod'
import type {
  CreateSubjectPayload,
  Subject,
  UpdateSubjectPayload,
} from '../types'

export const subjectFormSchema = z.object({
  code: z
    .string({ error: 'Kode Mata Pelajaran wajib diisi.' })
    .trim()
    .min(1, 'Kode Mata Pelajaran wajib diisi.'),
  name: z
    .string({ error: 'Nama Mata Pelajaran wajib diisi.' })
    .trim()
    .min(1, 'Nama Mata Pelajaran wajib diisi.'),
})

export type SubjectFormValues = z.output<typeof subjectFormSchema>

export function initialSubjectFormValues(
  data?: Subject | null,
): SubjectFormValues {
  return data
    ? {
        code: data.code ?? '',
        name: data.name,
      }
    : {
        code: '',
        name: '',
      }
}

export function toSubjectCreatePayload(
  values: SubjectFormValues,
): CreateSubjectPayload {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
  }
}

export function toSubjectUpdatePayload(
  values: SubjectFormValues,
): UpdateSubjectPayload {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
  }
}
