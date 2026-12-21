import type { QuestionItem } from '@/features/question-bank/domain/types'
import { SURPRISE_KINDS } from './types'
import type { BoxCell, SurpriseKind } from './types'

export interface GenerateBoardOptions {
  questionLimit: number | null
  shuffleBoxes: boolean
  enableSurprises: boolean
  random?: () => number
}

export function computeSurpriseCount(questionCount: number): number {
  if (questionCount <= 0) return 0
  return Math.min(6, Math.max(1, Math.round(questionCount * 0.2)))
}

function shuffleArray<T>(items: T[], random: () => number): T[] {
  const copy = [...items]
  for (let i = copy.length - 1; i > 0; i -= 1) {
    const j = Math.floor(random() * (i + 1))
    const current = copy[i]
    const swap = copy[j]
    if (current !== undefined && swap !== undefined) {
      copy[i] = swap
      copy[j] = current
    }
  }
  return copy
}

function buildSurpriseKinds(
  count: number,
  random: () => number,
): SurpriseKind[] {
  const kinds: SurpriseKind[] = []
  for (let i = 0; i < count; i += 1) {
    const kind = SURPRISE_KINDS[i % SURPRISE_KINDS.length]
    if (kind) kinds.push(kind)
  }
  return shuffleArray(kinds, random)
}

export function generateBoard(
  questions: QuestionItem[],
  options: GenerateBoardOptions,
): BoxCell[] {
  const random = options.random ?? Math.random
  const pool = options.shuffleBoxes
    ? shuffleArray(questions, random)
    : [...questions]
  const selected =
    options.questionLimit !== null && options.questionLimit < pool.length
      ? pool.slice(0, options.questionLimit)
      : pool

  const unnumbered: (
    | { kind: 'QUESTION'; question: QuestionItem }
    | { kind: 'SURPRISE'; surpriseKind: SurpriseKind }
  )[] = selected.map((question) => ({ kind: 'QUESTION', question }))

  let ordered = unnumbered
  if (options.enableSurprises && selected.length > 0) {
    const surprises = buildSurpriseKinds(
      computeSurpriseCount(selected.length),
      random,
    ).map((surpriseKind) => ({ kind: 'SURPRISE' as const, surpriseKind }))

    if (options.shuffleBoxes) {
      ordered = shuffleArray([...unnumbered, ...surprises], random)
    } else {
      ordered = [...unnumbered]
      for (const card of surprises) {
        const insertAt = Math.floor(random() * (ordered.length + 1))
        ordered.splice(insertAt, 0, card)
      }
    }
  }

  return ordered.map((entry, idx) =>
    entry.kind === 'QUESTION'
      ? {
          number: idx + 1,
          kind: 'QUESTION',
          question: entry.question,
          status: 'CLOSED',
        }
      : {
          number: idx + 1,
          kind: 'SURPRISE',
          surpriseKind: entry.surpriseKind,
          status: 'CLOSED',
        },
  )
}
