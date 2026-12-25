import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const issueCredentialSchema = z.object({
  subjectType: z.enum(['STUDENT', 'EMPLOYEE']),
  userId: z.string().min(1, 'Pilih pemegang kartu.'),
})

export const revokeCredentialSchema = z.object({
  reason: z
    .string()
    .trim()
    .min(3, 'Alasan pencabutan minimal 3 karakter.')
    .max(255, 'Alasan pencabutan maksimal 255 karakter.'),
})

export const issueCredentialTypedSchema = toTypedSchema(issueCredentialSchema)
export const revokeCredentialTypedSchema = toTypedSchema(revokeCredentialSchema)
