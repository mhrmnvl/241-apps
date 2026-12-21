import * as z from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import type { ExamPackageItemView } from '../types'

export type AdjustResolution = 'NORMAL' | 'BONUS_ALL' | 'KEY_OVERRIDE'

export interface AdjustKeyDraft {
  questionId: string
  resolution: AdjustResolution
  answerKey: string
  answerKeys: string
  answerValue: 'true' | 'false'
  acceptedText: string
  essayGuide: string
  reason: string
}

export function buildOverrideContent(
  type: ExamPackageItemView['type'],
  draft: AdjustKeyDraft,
): Record<string, unknown> {
  switch (type) {
    case 'TRUE_FALSE':
      return { answer: { value: draft.answerValue === 'true' } }
    case 'MULTIPLE_RESPONSE':
      return {
        answer: {
          keys: draft.answerKeys
            .split(',')
            .map((key) => key.trim().toUpperCase())
            .filter((key) => key.length > 0),
        },
      }
    case 'MULTIPLE_CHOICE':
      return { answer: { key: draft.answerKey.trim().toUpperCase() } }
    case 'SHORT_ANSWER':
      return {
        answer: {
          accepted: draft.acceptedText
            .split(',')
            .map((text) => text.trim())
            .filter((text) => text.length > 0),
        },
      }
    default:
      return { guideHtml: draft.essayGuide.trim() || null }
  }
}

export function buildAdjustKeySchema(
  getItem: () => ExamPackageItemView | null,
) {
  return toTypedSchema(
    z
      .object({
        questionId: z.string(),
        resolution: z.enum(['NORMAL', 'BONUS_ALL', 'KEY_OVERRIDE']),
        answerKey: z.string(),
        answerKeys: z.string(),
        answerValue: z.enum(['true', 'false']),
        acceptedText: z.string(),
        essayGuide: z.string(),
        reason: z
          .string()
          .trim()
          .min(5, 'Alasan minimal 5 karakter')
          .max(300, 'Alasan maksimal 300 karakter'),
      })
      .superRefine((draft, ctx) => {
        const item = getItem()
        if (!item) {
          ctx.addIssue({
            code: 'custom',
            path: ['questionId'],
            message: 'Pilih soal terlebih dahulu',
          })
          return
        }
        if (draft.resolution !== 'KEY_OVERRIDE') return
        if (item.type === 'MULTIPLE_CHOICE' && !draft.answerKey.trim()) {
          ctx.addIssue({
            code: 'custom',
            path: ['answerKey'],
            message: 'Kunci pengganti wajib diisi',
          })
        }
        if (item.type === 'MULTIPLE_RESPONSE' && !draft.answerKeys.trim()) {
          ctx.addIssue({
            code: 'custom',
            path: ['answerKeys'],
            message: 'Kunci pengganti wajib diisi',
          })
        }
        if (item.type === 'SHORT_ANSWER' && !draft.acceptedText.trim()) {
          ctx.addIssue({
            code: 'custom',
            path: ['acceptedText'],
            message: 'Jawaban diterima wajib diisi',
          })
        }
      }),
  )
}
