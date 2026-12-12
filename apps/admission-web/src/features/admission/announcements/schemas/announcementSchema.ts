import * as z from 'zod'

export const ALL_WAVES = 'ALL'

export const announcementSchema = z.object({
  title: z.string().trim().min(1, 'Judul wajib diisi').max(200),
  content: z.string().trim().min(1, 'Isi pengumuman wajib diisi'),
  waveId: z.string().default(ALL_WAVES),
})
