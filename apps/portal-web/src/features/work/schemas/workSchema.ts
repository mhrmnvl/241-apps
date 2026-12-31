import { z } from 'zod'
import { WORK_KINDS } from '../kinds'

export const workSchema = z
  .object({
    kind: z.string().pipe(z.enum(WORK_KINDS, 'Pilih jenis karya.')),
    title: z
      .string()
      .trim()
      .min(1, 'Judul wajib diisi.')
      .max(200, 'Judul maksimal 200 karakter.'),
    body: z.string().trim().max(6000, 'Teks maksimal 6000 karakter.'),
    imageFileId: z.string().nullable(),
    imageAltText: z
      .string()
      .trim()
      .max(300, 'Teks alternatif maksimal 300 karakter.'),
    studentName: z
      .string()
      .trim()
      .min(1, 'Nama siswa wajib diisi.')
      .max(100, 'Nama maksimal 100 karakter.'),
    className: z
      .string()
      .trim()
      .min(1, 'Kelas wajib diisi.')
      .max(50, 'Kelas maksimal 50 karakter.'),
  })
  .refine((work) => work.body || work.imageFileId, {
    path: ['body'],
    message: 'Isi teks atau pilih gambar.',
  })
  .refine((work) => !work.imageFileId || work.imageAltText, {
    path: ['imageAltText'],
    message: 'Teks alternatif wajib diisi.',
  })
