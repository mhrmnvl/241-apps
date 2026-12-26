import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { QUESTION_TYPES, type QuestionDraft } from '@/features/exam-bank/types'
import {
  cleanContent,
  emptyContent,
  validateDraft,
} from '@/features/exam-bank/utils/questionDraft'
import { plainExcerpt } from '@/features/exam-bank/utils/plainText'
import { examPackageService } from '../services/examPackageService'
import type { DraftCard } from '../types'

let cardSeq = 0

export function createDraftCard(): DraftCard {
  cardSeq += 1
  return {
    key: `soal-${cardSeq}`,
    type: 'MULTIPLE_CHOICE',
    draft: {
      bodyHtml: '',
      content: emptyContent('MULTIPLE_CHOICE'),
      points: 1,
    },
    authorId: '',
    error: null,
  }
}

export function snippetOfDraft(card: DraftCard): string {
  const text = plainExcerpt(card.draft.bodyHtml, 60)
  return text === '' ? 'Soal baru' : text
}

export function parseQuestionPoints(value: string | number): number {
  const text = String(value).replace(',', '.')
  return text === '' ? Number.NaN : Number(text)
}

export function validateDraftCard(card: DraftCard): string | null {
  return validateDraft(
    card.type,
    card.draft.bodyHtml,
    card.draft.content,
    card.draft.points,
  )
}

export async function saveDraftCards(
  packageId: string,
  cards: DraftCard[],
): Promise<DraftCard[]> {
  for (const card of cards) {
    if (card.error !== null) continue
    const result = await examPackageService.addQuestion(packageId, {
      type: card.type,
      bodyHtml: card.draft.bodyHtml,
      content: cleanContent(card.type, card.draft.content),
      points: card.draft.points,
      ...(card.authorId ? { authorEmployeeId: card.authorId } : {}),
    })
    if (!result.success) card.error = result.error
  }
  return cards.filter((card) => card.error !== null)
}

export function setCardDraft(card: DraftCard, next: QuestionDraft) {
  card.draft = next
  card.error = null
}

export function setCardPoints(card: DraftCard, value: string | number) {
  setCardDraft(card, { ...card.draft, points: parseQuestionPoints(value) })
}

export function changeCardType(card: DraftCard, value: AcceptableValue) {
  const next = QUESTION_TYPES.find((option) => option === value)
  if (next === undefined) return
  card.type = next
  setCardDraft(card, { ...card.draft, content: emptyContent(next) })
}
