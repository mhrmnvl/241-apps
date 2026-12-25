import { z } from 'zod'

export function createReferenceSchema(codeMaxLength: number | null) {
  return z.object({
    code:
      codeMaxLength === null
        ? z.string()
        : z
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
