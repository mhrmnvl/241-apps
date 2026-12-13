import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export function createReferenceSchema(codeMaxLength = 30) {
  return z.object({
    code: z
      .string()
      .trim()
      .min(1, 'Kode wajib diisi.')
      .max(codeMaxLength, `Kode maksimal ${codeMaxLength} karakter.`),
    name: z
      .string()
      .trim()
      .min(1, 'Nama wajib diisi.')
      .max(100, 'Nama maksimal 100 karakter.'),
  })
}

export function createReferenceTypedSchema(codeMaxLength = 30) {
  return toTypedSchema(createReferenceSchema(codeMaxLength))
}
