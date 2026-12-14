import * as z from 'zod'

export const cocurricularActivitySchema = z.object({
  dimension: z.string().min(1, 'DPL/Panca Cinta wajib dipilih.'),
  description: z
    .string()
    .trim()
    .min(1, 'Deskripsi wajib diisi.')
    .max(255, 'Deskripsi maksimal 255 karakter.'),
})

export type CocurricularActivityValues = z.infer<
  typeof cocurricularActivitySchema
>
