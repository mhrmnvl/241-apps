import type { GradingItem, PublicationState } from './grading'

const ITEM_TYPE_LABELS: Record<GradingItem['type'], string> = {
  MULTIPLE_CHOICE: 'Pilihan ganda',
  MULTIPLE_RESPONSE: 'Pilihan ganda kompleks',
  TRUE_FALSE: 'Benar atau salah',
  SHORT_ANSWER: 'Jawaban singkat',
  ESSAY: 'Uraian',
}

export const itemTypeLabel = (type: GradingItem['type']): string =>
  ITEM_TYPE_LABELS[type]

export function chosenKeys(answer: GradingItem['answer']): string[] {
  if (!answer) return []
  if ('key' in answer && typeof answer.key === 'string') return [answer.key]
  if ('keys' in answer && Array.isArray(answer.keys)) {
    return answer.keys.map(String)
  }
  return []
}

export function booleanAnswer(
  answer: GradingItem['answer'],
): boolean | undefined {
  if (answer && 'value' in answer && typeof answer.value === 'boolean') {
    return answer.value
  }
  return undefined
}

export const booleanLabel = (value: boolean | null | undefined): string =>
  value === true ? 'Benar' : value === false ? 'Salah' : '-'

export const publicationLabel = (state: PublicationState): string => {
  if (state === 'SENT') return 'Terkirim ke penilaian'
  if (state === 'PENDING') return 'Menunggu dikirim'
  return '-'
}

export function answerText(answer: GradingItem['answer']): string {
  return answer && 'text' in answer && typeof answer.text === 'string'
    ? answer.text
    : ''
}

export function isAnswered(answer: GradingItem['answer']): boolean {
  if (!answer) return false
  if ('text' in answer) return answerText(answer).trim() !== ''
  if ('keys' in answer) return answer.keys.length > 0
  return true
}

export const isCorrectable = (item: GradingItem): boolean =>
  !item.manual && !isAnswered(item.answer)

export const formatScore = (value: number): string =>
  value.toLocaleString('id-ID', { maximumFractionDigits: 2 })
