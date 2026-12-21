import { z } from 'zod'

export const CHOICE_KEYS = ['A', 'B', 'C', 'D'] as const

export const choiceKeySchema = z.enum(CHOICE_KEYS)

export type ChoiceKey = z.infer<typeof choiceKeySchema>

export const multipleChoiceOptionSchema = z.object({
  key: choiceKeySchema,
  text: z.string().trim().min(1, 'Teks opsi wajib diisi'),
})

export type MultipleChoiceOption = z.infer<typeof multipleChoiceOptionSchema>

const optionalPointsSchema = z
  .number()
  .int('Poin harus bilangan bulat')
  .positive('Poin harus lebih dari 0')
  .optional()

const IMAGE_DATA_URL_RE = /^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]+$/

const optionalImageSchema = z
  .string()
  .regex(
    IMAGE_DATA_URL_RE,
    'Gambar harus berformat data URL PNG, JPG, atau WebP',
  )
  .optional()

export const shortAnswerQuestionSchema = z.object({
  id: z.string().min(1),
  type: z.literal('SHORT_ANSWER'),
  prompt: z.string().trim().min(1, 'Pertanyaan wajib diisi'),
  answer: z.string().trim().min(1, 'Kunci jawaban wajib diisi'),
  imageDataUrl: optionalImageSchema,
  points: optionalPointsSchema,
})

export const multipleChoiceQuestionSchema = z
  .object({
    id: z.string().min(1),
    type: z.literal('MULTIPLE_CHOICE'),
    prompt: z.string().trim().min(1, 'Pertanyaan wajib diisi'),
    options: z
      .array(multipleChoiceOptionSchema)
      .min(2, 'Pilihan ganda minimal memiliki 2 opsi')
      .max(4, 'Pilihan ganda maksimal memiliki 4 opsi'),
    correctKey: choiceKeySchema,
    imageDataUrl: optionalImageSchema,
    points: optionalPointsSchema,
  })
  .superRefine((item, ctx) => {
    const keys = new Set(item.options.map((opt) => opt.key))
    if (keys.size !== item.options.length) {
      ctx.addIssue({
        code: 'custom',
        message: 'Huruf opsi tidak boleh duplikat',
        path: ['options'],
      })
    }
    if (!keys.has(item.correctKey)) {
      ctx.addIssue({
        code: 'custom',
        message: `Kunci jawaban ${item.correctKey} tidak ada di daftar opsi`,
        path: ['correctKey'],
      })
    }
  })

export const questionItemSchema = z.discriminatedUnion('type', [
  shortAnswerQuestionSchema,
  multipleChoiceQuestionSchema,
])

export type ShortAnswerQuestion = z.infer<typeof shortAnswerQuestionSchema>
export type MultipleChoiceQuestion = z.infer<
  typeof multipleChoiceQuestionSchema
>
export type QuestionItem = z.infer<typeof questionItemSchema>
export type QuestionType = QuestionItem['type']

export const questionPackSchema = z.object({
  schemaVersion: z.literal(1, {
    error: 'Versi format paket soal tidak didukung',
  }),
  id: z.string().min(1, 'ID paket tidak valid'),
  title: z.string().trim().min(1, 'Judul paket wajib diisi'),
  subject: z.string().trim(),
  description: z.string().trim(),
  createdAt: z.string().min(1, 'Tanggal buat tidak valid'),
  updatedAt: z.string().min(1, 'Tanggal ubah tidak valid'),
  questions: z.array(questionItemSchema),
})

export type QuestionPack = z.infer<typeof questionPackSchema>

export interface CsvRowError {
  rowNumber: number
  message: string
}

export interface CsvParseResult {
  questions: QuestionItem[]
  errors: CsvRowError[]
}

export type ImportPackResult =
  { ok: true; pack: QuestionPack } | { ok: false; error: string }
