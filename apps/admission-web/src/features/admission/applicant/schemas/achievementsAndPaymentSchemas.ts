import * as z from 'zod'
import {
  isKipScholarship,
  resolveOptions,
  todayJakarta,
  yearSchema,
} from './commonSchemas'
import type { OptionSource } from './commonSchemas'

const achievementEntrySchema = z.object({
  year: yearSchema,
  competitionName: z.string().trim().min(1, 'Nama lomba wajib diisi').max(150),
  competitionFieldId: z.string().min(1, 'Bidang wajib dipilih'),
  organizer: z.string().max(150),
  competitionLevelId: z.string().min(1, 'Tingkat wajib dipilih'),
  rank: z.string().trim().min(1, 'Peringkat wajib diisi').max(50),
  fileId: z.string(),
  fileName: z.string(),
})

const scholarshipEntrySchema = z.object({
  year: yearSchema,
  categoryId: z.string().min(1, 'Kategori wajib dipilih'),
  scholarshipName: z
    .string()
    .trim()
    .min(1, 'Nama beasiswa wajib diisi')
    .max(150),
  providerName: z
    .string()
    .trim()
    .min(1, 'Instansi pemberi wajib diisi')
    .max(150),
  providerTypeId: z.string().min(1, 'Jenis instansi wajib dipilih'),
  duration: z.string().max(50),
  kipNumber: z.string().max(30),
  amount: z.string().refine((v) => !v || Number(v) >= 0, 'Jumlah tidak valid'),
  fileId: z.string(),
  fileName: z.string(),
})

export const achievementsSchema = z.object({
  achievements: z.array(achievementEntrySchema).max(20),
  scholarships: z.array(scholarshipEntrySchema).max(20),
})

export function achievementsSchemaFor(categoriesSource: OptionSource) {
  return achievementsSchema.superRefine((value, ctx) => {
    const categories = resolveOptions(categoriesSource)
    value.scholarships.forEach((row, index) => {
      if (
        isKipScholarship(categories, row.categoryId) &&
        !row.kipNumber.trim()
      ) {
        ctx.addIssue({
          code: 'custom',
          path: ['scholarships', index, 'kipNumber'],
          message: 'No. KIP wajib diisi',
        })
      }
    })
  })
}

export const paymentSchema = z.object({
  bankAccountId: z.string().min(1, 'Pilih rekening tujuan transfer'),
  bankName: z.string().trim().min(1, 'Nama bank wajib diisi').max(100),
  senderAccountName: z
    .string()
    .trim()
    .min(1, 'Nama pengirim wajib diisi')
    .max(100),
  transferDate: z
    .string()
    .min(1, 'Tanggal transfer wajib diisi')
    .refine(
      (v) => v <= todayJakarta(),
      'Tanggal transfer tidak boleh melewati hari ini',
    ),
})
