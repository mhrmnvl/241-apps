import * as z from 'zod'

export const studentScoreNoteSchema = z.object({
  note: z.string().max(500, 'Catatan maksimal 500 karakter.'),
})

export type StudentScoreNoteValues = z.infer<typeof studentScoreNoteSchema>
