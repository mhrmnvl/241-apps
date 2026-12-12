import * as z from 'zod'
import { countSchema, phoneSchema, todayJakarta } from './commonSchemas'

export const personalSchema = z.object({
  fullName: z.string().trim().min(1, 'Nama lengkap wajib diisi').max(100),
  nickname: z.string().max(50).optional().default(''),
  gender: z.string().min(1, 'Jenis kelamin wajib dipilih'),
  birthPlace: z.string().trim().min(1, 'Tempat lahir wajib diisi').max(100),
  birthDate: z
    .string()
    .min(1, 'Tanggal lahir wajib diisi')
    .refine(
      (v) => v >= '2000-01-01' && v <= todayJakarta(),
      'Tanggal lahir tidak valid',
    ),
  nik: z.string().refine((v) => /^\d{16}$/.test(v), {
    error: (issue) =>
      issue.input ? 'NIK harus 16 digit angka' : 'NIK wajib diisi',
  }),
  nisn: z
    .string()
    .optional()
    .default('')
    .refine((v) => !v || /^\d{10}$/.test(v), 'NISN harus 10 digit angka'),
  religionId: z.string().min(1, 'Agama wajib dipilih'),
  childOrder: countSchema(1, 'Anak ke- harus 1 sampai 30'),
  siblingCount: countSchema(0, 'Jumlah saudara harus 0 sampai 30'),
  phone: phoneSchema,
  hobby: z.string().max(100).optional().default(''),
  aspiration: z.string().max(100).optional().default(''),
  financingSourceId: z.string().min(1, 'Yang membiayai sekolah wajib dipilih'),
  disabilityTypeId: z.string().optional().default(''),
  specialNeedId: z.string().optional().default(''),
})
