import * as z from 'zod'

function parseNumberOrZero(value: unknown): number {
  if (value === '' || value === null || value === undefined) return 0
  return Number(value)
}

function parseOptionalInt(value: unknown): number {
  if (value === '' || value === null || value === undefined) return Number.NaN
  return Number(value)
}

export const waveSchema = z
  .object({
    code: z.string().trim().min(1, 'Kode wajib diisi').max(30),
    name: z.string().trim().min(1, 'Nama gelombang wajib diisi').max(100),
    academicYearId: z.string().min(1, 'Tahun ajaran wajib dipilih'),
    startDate: z.string().min(1, 'Tanggal mulai wajib diisi'),
    endDate: z.string().min(1, 'Tanggal selesai wajib diisi'),
    quota: z.preprocess(
      parseOptionalInt,
      z
        .number()
        .int('Kuota harus bilangan bulat')
        .min(1, 'Kuota minimal 1')
        .max(10_000, 'Kuota maksimal 10.000'),
    ),
    registrationFee: z.preprocess(
      parseNumberOrZero,
      z
        .number()
        .int('Biaya harus bilangan bulat')
        .min(0, 'Biaya tidak boleh negatif'),
    ),
    description: z.string().max(1000).default(''),
    isActive: z.boolean().default(true),
  })
  .refine(
    (data) =>
      !data.startDate || !data.endDate || data.endDate >= data.startDate,
    {
      message: 'Tanggal selesai tidak boleh sebelum tanggal mulai',
      path: ['endDate'],
    },
  )
