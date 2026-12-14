import * as z from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'

export function buildFieldNoteSchema(hasParticipant: () => boolean) {
  return toTypedSchema(
    z
      .object({
        studentId: z.string(),
        category: z.string().trim().min(1, 'Kategori wajib diisi').max(50),
        note: z
          .string()
          .trim()
          .min(1, 'Catatan wajib diisi')
          .max(300, 'Catatan maksimal 300 karakter'),
      })
      .superRefine((value, ctx) => {
        if (!hasParticipant() && value.studentId === '') {
          ctx.addIssue({
            code: 'custom',
            path: ['studentId'],
            message: 'Peserta wajib dipilih',
          })
        }
      }),
  )
}
