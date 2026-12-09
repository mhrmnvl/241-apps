import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { CreateEthicsRuleInput, UpdateEthicsRuleInput } from '../types'

export const ethicsRuleZod = z.object({
  code: z
    .string()
    .trim()
    .min(1, 'Kode aturan wajib diisi')
    .max(40, 'Kode aturan maksimal 40 karakter'),
  article: z
    .string()
    .trim()
    .min(1, 'Pasal aturan wajib diisi')
    .max(80, 'Pasal aturan maksimal 80 karakter'),
  title: z
    .string()
    .trim()
    .min(1, 'Judul aturan wajib diisi')
    .max(200, 'Judul aturan maksimal 200 karakter'),
  description: z.string().trim().min(1, 'Deskripsi aturan wajib diisi'),
  severity: z.enum(['LIGHT', 'MODERATE', 'SEVERE']),
  points: z
    .number()
    .int('Poin harus berupa bilangan bulat')
    .min(0, 'Poin tidak boleh negatif'),
  defaultSanction: z.string().max(300, 'Sanksi bawaan maksimal 300 karakter'),
  isActive: z.boolean(),
  sortOrder: z
    .number()
    .int('Urutan harus berupa bilangan bulat')
    .min(0, 'Urutan minimal 0'),
})

export type EthicsRuleFormValues = z.infer<typeof ethicsRuleZod>
export const ethicsRuleFormSchema = toTypedSchema(ethicsRuleZod)

function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function toCreateEthicsRuleInput(
  form: EthicsRuleFormValues,
): CreateEthicsRuleInput {
  return {
    code: form.code.trim(),
    article: form.article.trim(),
    title: form.title.trim(),
    description: form.description.trim(),
    severity: form.severity,
    points: form.points,
    defaultSanction: emptyToNull(form.defaultSanction),
    isActive: form.isActive,
    sortOrder: form.sortOrder,
  }
}

export function toUpdateEthicsRuleInput(
  form: EthicsRuleFormValues,
): UpdateEthicsRuleInput {
  return {
    code: form.code.trim(),
    article: form.article.trim(),
    title: form.title.trim(),
    description: form.description.trim(),
    severity: form.severity,
    points: form.points,
    defaultSanction: emptyToNull(form.defaultSanction),
    isActive: form.isActive,
    sortOrder: form.sortOrder,
  }
}
