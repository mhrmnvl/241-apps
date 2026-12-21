import { z } from 'zod'
import { CHOICE_KEYS } from '../domain/types'
import type {
  ChoiceKey,
  MultipleChoiceOption,
  QuestionItem,
  QuestionType,
} from '../domain/types'

export const packMetaFormSchema = z.object({
  title: z.string().trim().min(1, 'Judul paket wajib diisi'),
  subject: z.string().trim(),
  description: z.string().trim(),
})

export type PackMetaFormValues = z.infer<typeof packMetaFormSchema>

export interface QuestionDraft {
  type: QuestionType
  prompt: string
  answer: string
  optionA: string
  optionB: string
  optionC: string
  optionD: string
  correctKey: ChoiceKey
  pointsText: string
  imageDataUrl?: string
}

export function createQuestionDraft(
  existing: QuestionItem | null,
): QuestionDraft {
  if (!existing) {
    return {
      type: 'MULTIPLE_CHOICE',
      prompt: '',
      answer: '',
      optionA: '',
      optionB: '',
      optionC: '',
      optionD: '',
      correctKey: 'A',
      pointsText: '',
    }
  }
  const byKey = new Map<ChoiceKey, string>()
  if (existing.type === 'MULTIPLE_CHOICE') {
    for (const opt of existing.options) byKey.set(opt.key, opt.text)
  }
  return {
    type: existing.type,
    prompt: existing.prompt,
    answer: existing.type === 'SHORT_ANSWER' ? existing.answer : '',
    optionA: byKey.get('A') ?? '',
    optionB: byKey.get('B') ?? '',
    optionC: byKey.get('C') ?? '',
    optionD: byKey.get('D') ?? '',
    correctKey: existing.type === 'MULTIPLE_CHOICE' ? existing.correctKey : 'A',
    pointsText: existing.points !== undefined ? String(existing.points) : '',
    imageDataUrl: existing.imageDataUrl,
  }
}

export function buildQuestionFromDraft(
  draft: QuestionDraft,
  existingId?: string,
): { ok: true; item: QuestionItem } | { ok: false; error: string } {
  const prompt = draft.prompt.trim()
  if (!prompt) return { ok: false, error: 'Teks pertanyaan wajib diisi.' }

  let points: number | undefined
  const rawPoints = draft.pointsText.trim()
  if (rawPoints) {
    if (!/^\d+$/.test(rawPoints) || Number.parseInt(rawPoints, 10) <= 0) {
      return { ok: false, error: 'Poin harus berupa bilangan bulat positif.' }
    }
    points = Number.parseInt(rawPoints, 10)
  }

  const id = existingId ?? crypto.randomUUID()
  const optionalFields = {
    ...(draft.imageDataUrl ? { imageDataUrl: draft.imageDataUrl } : {}),
    ...(points !== undefined ? { points } : {}),
  }

  if (draft.type === 'SHORT_ANSWER') {
    const answer = draft.answer.trim()
    if (!answer) return { ok: false, error: 'Kunci jawaban wajib diisi.' }
    return {
      ok: true,
      item: {
        id,
        type: 'SHORT_ANSWER',
        prompt,
        answer,
        ...optionalFields,
      },
    }
  }

  const rawOptions: Record<ChoiceKey, string> = {
    A: draft.optionA.trim(),
    B: draft.optionB.trim(),
    C: draft.optionC.trim(),
    D: draft.optionD.trim(),
  }
  const options: MultipleChoiceOption[] = CHOICE_KEYS.filter(
    (key) => rawOptions[key].length > 0,
  ).map((key) => ({ key, text: rawOptions[key] }))

  if (options.length < 2) {
    return { ok: false, error: 'Pilihan ganda minimal mengisi 2 opsi.' }
  }
  if (!options.some((opt) => opt.key === draft.correctKey)) {
    return {
      ok: false,
      error: `Kunci jawaban mengarah ke opsi ${draft.correctKey} yang kosong.`,
    }
  }

  return {
    ok: true,
    item: {
      id,
      type: 'MULTIPLE_CHOICE',
      prompt,
      options,
      correctKey: draft.correctKey,
      ...optionalFields,
    },
  }
}
