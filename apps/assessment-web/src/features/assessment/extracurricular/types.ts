import type { components } from '@mts241alikhlash/assessment-api'

export type ExtracurricularGrade = components['schemas']['PredicateLetter']
export type ExtracurricularScoreSummary =
  components['schemas']['ExtracurricularScoreSummaryDto']
export type ExtracurricularScore =
  components['schemas']['ExtracurricularScoreDto']
export type ExtracurricularScoreInput =
  components['schemas']['ExtracurricularScoreInput']

export function toExtracurricularGrade(
  value: string,
): ExtracurricularGrade | null {
  return value === 'A' || value === 'B' || value === 'C' || value === 'D'
    ? value
    : null
}
