import type { components } from '@mts241alikhlash/assessment-api'
import type { AssessmentType } from '@/features/assessment/assessment-item'

export type AssessmentWeight = components['schemas']['AssessmentWeightDto']
export type ReplaceAssessmentWeightsPayload =
  components['schemas']['ReplaceAssessmentWeightsRequest']

export type WeightPart = 'SUMMATIVE' | 'FINAL'
export type PartWeights = Record<WeightPart, number>

export const WEIGHT_PARTS: WeightPart[] = ['SUMMATIVE', 'FINAL']

export const WEIGHT_PART_LABELS: Record<WeightPart, string> = {
  SUMMATIVE: 'Sumatif',
  FINAL: 'ASAS',
}

export const ASSESSMENT_WEIGHT_TOTAL = 100

export const DEFAULT_PART_WEIGHTS: PartWeights = { SUMMATIVE: 60, FINAL: 40 }

export const emptyPartWeights = (): PartWeights => ({ SUMMATIVE: 0, FINAL: 0 })

const twoDecimals = (value: number) => Math.round(value * 100) / 100

export function toPartWeights(rows: AssessmentWeight[]): PartWeights {
  const parts = emptyPartWeights()
  for (const row of rows) {
    if (row.type === 'FINAL') parts.FINAL += Number(row.weight)
    else parts.SUMMATIVE += Number(row.weight)
  }
  return {
    SUMMATIVE: twoDecimals(parts.SUMMATIVE),
    FINAL: twoDecimals(parts.FINAL),
  }
}

export type SummativeType = Exclude<AssessmentType, 'FINAL'>
export type SummativeShares = Record<SummativeType, number>

export const SUMMATIVE_TYPES: SummativeType[] = [
  'DAILY',
  'ASSIGNMENT',
  'PRACTICAL',
  'MIDTERM',
]

export const emptySummativeShares = (): SummativeShares => ({
  DAILY: 0,
  ASSIGNMENT: 0,
  PRACTICAL: 0,
  MIDTERM: 0,
})

export function sharesTotal(shares: SummativeShares): number {
  return twoDecimals(
    SUMMATIVE_TYPES.reduce((sum, type) => sum + shares[type], 0),
  )
}

export function toSummativeShares(rows: AssessmentWeight[]): SummativeShares {
  const shares = emptySummativeShares()
  const split = rows.some((row) => row.type !== 'DAILY' && row.type !== 'FINAL')
  if (!split) return shares
  const summative = rows
    .filter((row) => row.type !== 'FINAL')
    .reduce((sum, row) => sum + Number(row.weight), 0)
  if (summative <= 0) return shares
  for (const row of rows) {
    if (row.type === 'FINAL') continue
    shares[row.type] = twoDecimals((Number(row.weight) / summative) * 100)
  }
  return shares
}

export function toWeightRows(
  parts: PartWeights,
  shares: SummativeShares,
): AssessmentWeight[] {
  const finalRow: AssessmentWeight = { type: 'FINAL', weight: parts.FINAL }
  if (sharesTotal(shares) === 0) {
    return [{ type: 'DAILY', weight: parts.SUMMATIVE }, finalRow]
  }
  return [
    ...SUMMATIVE_TYPES.map((type) => ({
      type,
      weight: (shares[type] * parts.SUMMATIVE) / 100,
    })),
    finalRow,
  ]
}
