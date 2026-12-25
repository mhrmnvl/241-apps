import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { DRIVABLE_TYPES } from '../../shared/labels'
import type {
  CreateSalaryComponentInput,
  UpdateSalaryComponentInput,
} from '../types'

export const salaryComponentSchema = z
  .object({
    code: z
      .string()
      .trim()
      .min(2, 'Kode wajib diisi.')
      .regex(/^[A-Z][A-Z0-9_]*$/, 'Gunakan HURUF_BESAR_DAN_GARIS_BAWAH.'),
    name: z.string().trim().min(2, 'Nama wajib diisi.'),
    type: z.enum(['BASE', 'ALLOWANCE', 'ATTENDANCE_DRIVEN', 'DEDUCTION']),
    driver: z
      .enum([
        'PRESENT_DAYS',
        'ABSENT_DAYS',
        'LATE_COUNT',
        'LATE_MINUTES',
        'EARLY_LEAVE_COUNT',
        'LEAVE_DAYS',
        'OFFICIAL_DUTY_DAYS',
      ])
      .optional(),
    isActive: z.boolean().default(true),
  })
  .refine(
    (value) => value.type !== 'ATTENDANCE_DRIVEN' || Boolean(value.driver),
    {
      message: 'Komponen berbasis kehadiran harus punya dasar perhitungan.',
      path: ['driver'],
    },
  )

export const salaryComponentTypedSchema = toTypedSchema(salaryComponentSchema)

export type SalaryComponentFormValues = z.infer<typeof salaryComponentSchema>

export function buildSalaryComponentPayload(
  values: SalaryComponentFormValues,
): CreateSalaryComponentInput & UpdateSalaryComponentInput {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    type: values.type,
    driver: DRIVABLE_TYPES.includes(values.type)
      ? (values.driver ?? null)
      : null,
    isActive: values.isActive,
  }
}
