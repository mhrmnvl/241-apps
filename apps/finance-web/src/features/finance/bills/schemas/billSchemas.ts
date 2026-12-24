import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { PAYER_KIND_VALUES } from '../../shared/config'
import type { BillLineItem } from '../../shared/types'

export type BulkTargetMode = 'ALL' | 'GRADE' | 'CLASSROOM' | 'MANUAL'

export const issueBillFormSchema = toTypedSchema(
  z
    .object({
      payerKind: z.enum(PAYER_KIND_VALUES),
      payerUserId: z.string().min(1, 'Pembayar wajib dipilih'),
      mode: z.enum(['FEE_TYPE', 'FEE_PACKAGE']),
      feeTypeId: z.string().optional().default(''),
      feePackageId: z.string().optional().default(''),
      academicYearId: z.string().min(1, 'Tahun ajaran wajib dipilih'),
      semesterId: z.string().optional().default(''),
      periodMonth: z.string().optional().default('NONE'),
      periodYear: z.number().optional().default(currentYearWib()),
      issueDate: z.string().min(1, 'Tanggal terbit wajib diisi'),
      dueDate: z.string().optional().default(''),
      isOpeningBalance: z.boolean(),
      amount: z
        .number()
        .int('Nominal tagihan harus berupa bilangan bulat')
        .optional()
        .default(0),
      note: z
        .string()
        .max(1000, 'Catatan maksimal 1000 karakter')
        .optional()
        .default(''),
    })
    .superRefine((value, ctx) => {
      if (value.mode === 'FEE_TYPE') {
        if (!value.feeTypeId) {
          ctx.addIssue({
            code: 'custom',
            path: ['feeTypeId'],
            message: 'Jenis biaya wajib dipilih',
          })
        }
        if (Number(value.amount) <= 0) {
          ctx.addIssue({
            code: 'custom',
            path: ['amount'],
            message: 'Nominal tagihan harus lebih dari 0',
          })
        }
      } else if (!value.feePackageId) {
        ctx.addIssue({
          code: 'custom',
          path: ['feePackageId'],
          message: 'Paket biaya PPDB wajib dipilih',
        })
      }

      if (value.periodMonth !== 'NONE') {
        if (
          !Number.isInteger(value.periodYear) ||
          value.periodYear < 2000 ||
          value.periodYear > 2100
        ) {
          ctx.addIssue({
            code: 'custom',
            path: ['periodYear'],
            message: 'Tahun periode harus di antara 2000 dan 2100',
          })
        }
      }
    }),
)

export const bulkSppFormSchema = toTypedSchema(
  z
    .object({
      feeTypeId: z.string().min(1, 'Jenis biaya SPP bulanan wajib dipilih'),
      academicYearId: z.string().min(1, 'Tahun ajaran wajib dipilih'),
      semesterId: z.string().optional().default(''),
      periodMonth: z.string().min(1, 'Bulan periode wajib dipilih'),
      periodYear: z
        .number({ message: 'Tahun periode wajib diisi' })
        .int('Tahun harus bilangan bulat')
        .min(2000, 'Tahun minimal 2000')
        .max(2100, 'Tahun maksimal 2100'),
      issueDate: z.string().optional().default(''),
      dueDate: z.string().optional().default(''),
      targetMode: z.enum(['ALL', 'GRADE', 'CLASSROOM', 'MANUAL']),
      gradeId: z.string().optional().default(''),
      classroomId: z.string().optional().default(''),
      userIds: z.array(z.string()).default([]),
      note: z
        .string()
        .max(1000, 'Catatan maksimal 1000 karakter')
        .optional()
        .default(''),
    })
    .superRefine((value, ctx) => {
      if (value.targetMode === 'GRADE' && !value.gradeId) {
        ctx.addIssue({
          code: 'custom',
          path: ['gradeId'],
          message: 'Tingkat kelas wajib dipilih',
        })
      }
      if (value.targetMode === 'CLASSROOM' && !value.classroomId) {
        ctx.addIssue({
          code: 'custom',
          path: ['classroomId'],
          message: 'Kelas wajib dipilih',
        })
      }
      if (value.targetMode === 'MANUAL' && value.userIds.length === 0) {
        ctx.addIssue({
          code: 'custom',
          path: ['userIds'],
          message: 'Pilih minimal 1 siswa untuk target manual',
        })
      }
    }),
)

export function createAdjustBillSchema(
  getItemsById: () => ReadonlyMap<string, BillLineItem>,
) {
  return toTypedSchema(
    z
      .object({
        kind: z.enum(['WAIVER', 'WRITEOFF']),
        itemId: z.string().min(1, 'Item tagihan wajib dipilih'),
        amount: z
          .number({ message: 'Nominal koreksi harus lebih dari 0' })
          .int('Nominal koreksi harus berupa bilangan bulat')
          .positive('Nominal koreksi harus lebih dari 0'),
        adjustmentDate: z.string().optional().default(''),
        reason: z
          .string()
          .trim()
          .min(1, 'Alasan koreksi wajib diisi')
          .max(1000, 'Alasan maksimal 1000 karakter'),
      })
      .superRefine((value, ctx) => {
        const item = getItemsById().get(value.itemId)
        if (item && value.amount > item.remainingAmount) {
          ctx.addIssue({
            code: 'custom',
            path: ['amount'],
            message: 'Nominal koreksi tidak boleh melebihi sisa item tagihan',
          })
        }
      }),
  )
}
