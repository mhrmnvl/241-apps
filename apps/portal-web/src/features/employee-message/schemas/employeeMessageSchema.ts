import { z } from 'zod'

export const employeeMessageSchema = z.object({
  employeeId: z.string().min(1, 'Pilih pegawai.'),
  message: z
    .string()
    .trim()
    .min(1, 'Pesan wajib diisi.')
    .max(200, 'Pesan maksimal 200 karakter.'),
})
