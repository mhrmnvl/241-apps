import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { AccountItem } from '../../shared/types'

export const fundFormSchema = toTypedSchema(
  z.object({
    code: z
      .string()
      .trim()
      .min(1, 'Kode pos wajib diisi')
      .max(30, 'Kode pos maksimal 30 karakter'),
    name: z
      .string()
      .trim()
      .min(1, 'Nama pos wajib diisi')
      .max(150, 'Nama pos maksimal 150 karakter'),
    restriction: z.enum(['UNRESTRICTED', 'RESTRICTED']),
    description: z.string().max(500, 'Deskripsi maksimal 500 karakter'),
    sortOrder: z.number().int().min(0, 'Urutan minimal 0'),
  }),
)

export function createCategoryFormSchema(
  getAccounts: () => readonly AccountItem[],
) {
  return toTypedSchema(
    z
      .object({
        code: z
          .string()
          .trim()
          .min(1, 'Kode kategori wajib diisi')
          .max(50, 'Kode kategori maksimal 50 karakter'),
        name: z
          .string()
          .trim()
          .min(1, 'Nama kategori wajib diisi')
          .max(150, 'Nama kategori maksimal 150 karakter'),
        direction: z.enum(['INFLOW', 'OUTFLOW']),
        scope: z.enum(['GENERAL', 'INTERNAL', 'EXTERNAL']),
        coaAccountId: z.string().min(1, 'Akun COA wajib dipilih'),
      })
      .superRefine((value, ctx) => {
        const account = getAccounts().find(
          (item) => item.id === value.coaAccountId,
        )
        if (!account) return
        const expectedType =
          value.direction === 'INFLOW' ? 'REVENUE' : 'EXPENSE'
        if (account.type !== expectedType) {
          ctx.addIssue({
            code: 'custom',
            path: ['coaAccountId'],
            message:
              value.direction === 'INFLOW'
                ? 'Kategori pemasukan harus terhubung ke akun Pendapatan'
                : 'Kategori pengeluaran harus terhubung ke akun Beban',
          })
        }
      }),
  )
}
