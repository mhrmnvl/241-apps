import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { CreateSalaryAssignmentInput } from '../types'

export const salaryAssignmentSchema = z.object({
  componentId: z.string().uuid('Pilih komponen gaji.'),
  value: z
    .string()
    .trim()
    .regex(
      /^\d+$/,
      'Isi bilangan bulat Rupiah tanpa desimal atau titik ribuan.',
    ),
  effectiveFrom: z.string().min(10, 'Pilih tanggal berlaku.'),
})

export const salaryAssignmentTypedSchema = toTypedSchema(salaryAssignmentSchema)

export type SalaryAssignmentFormValues = z.infer<typeof salaryAssignmentSchema>

export function buildSalaryAssignmentPayload(
  userId: string,
  values: SalaryAssignmentFormValues,
  isDriven: boolean,
): CreateSalaryAssignmentInput {
  const numericValue = Number(values.value)
  return {
    userId,
    componentId: values.componentId,
    amount: isDriven ? null : numericValue,
    rate: isDriven ? numericValue : null,
    effectiveFrom: values.effectiveFrom,
  }
}
