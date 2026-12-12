import { z } from 'zod'

export function createReferenceSchema(showCode: boolean) {
  return z.object({
    code: showCode
      ? z
          .string()
          .trim()
          .min(1, 'Kode wajib diisi.')
          .max(20, 'Kode maksimal 20 karakter.')
      : z.string().optional().default(''),
    name: z
      .string()
      .trim()
      .min(1, 'Nama wajib diisi.')
      .max(100, 'Nama maksimal 100 karakter.'),
  })
}
