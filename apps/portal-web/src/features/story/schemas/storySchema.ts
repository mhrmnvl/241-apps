import { z } from 'zod'
import { STORY_KINDS } from '../kinds'

export const storySchema = z.object({
  kind: z.string().pipe(z.enum(STORY_KINDS, 'Pilih jenis cerita.')),
  body: z
    .string()
    .trim()
    .min(1, 'Isi cerita wajib diisi.')
    .max(1000, 'Isi cerita maksimal 1000 karakter.'),
  name: z
    .string()
    .trim()
    .min(1, 'Nama wajib diisi.')
    .max(100, 'Nama maksimal 100 karakter.'),
  detail: z
    .string()
    .trim()
    .min(1, 'Keterangan wajib diisi.')
    .max(100, 'Keterangan maksimal 100 karakter.'),
})
