import * as z from 'zod'

export interface BudgetLineDraft {
  fundId: string
  categoryId: string
  plannedAmount: number
  note: string
}

export function computeBudgetTotalPercent(
  realized: number,
  planned: number,
): number | null {
  if (planned <= 0) return null
  return Math.round((realized / planned) * 10_000) / 100
}

export function createBudgetPlanSchema(savingsFundIds: () => Set<string>) {
  return z
    .object({
      academicYearId: z.string().min(1, 'Tahun ajaran wajib dipilih'),
      name: z.string().trim().min(1, 'Nama rencana anggaran wajib diisi'),
      startDate: z.string().min(1, 'Tanggal mulai wajib diisi'),
      endDate: z.string().min(1, 'Tanggal selesai wajib diisi'),
      lines: z
        .array(
          z.object({
            fundId: z.string().min(1, 'Pos dana wajib dipilih'),
            categoryId: z.string().min(1, 'Kategori wajib dipilih'),
            plannedAmount: z
              .number('Pagu wajib berupa angka')
              .int('Pagu harus bilangan bulat Rupiah')
              .positive('Pagu harus lebih dari 0'),
            note: z.string().optional(),
          }),
        )
        .min(1, 'Minimal satu baris pos dan kategori anggaran diperlukan'),
    })
    .superRefine((val, ctx) => {
      if (val.endDate < val.startDate) {
        ctx.addIssue({
          code: 'custom',
          path: ['endDate'],
          message: 'Tanggal selesai tidak boleh sebelum tanggal mulai',
        })
      }
      const forbiddenFunds = savingsFundIds()
      const seenPairs = new Set<string>()
      val.lines.forEach((line, index) => {
        if (forbiddenFunds.has(line.fundId)) {
          ctx.addIssue({
            code: 'custom',
            path: ['lines', index, 'fundId'],
            message: 'Pos Tabungan tidak dapat dianggarkan dalam RAPBM',
          })
        }
        const pairKey = `${line.fundId}:${line.categoryId}`
        if (line.fundId && line.categoryId && seenPairs.has(pairKey)) {
          ctx.addIssue({
            code: 'custom',
            path: ['lines', index, 'categoryId'],
            message: 'Kombinasi pos dana dan kategori tidak boleh duplikat',
          })
        }
        seenPairs.add(pairKey)
      })
    })
}
