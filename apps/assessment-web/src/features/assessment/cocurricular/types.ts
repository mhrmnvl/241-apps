import type { components } from '@mts241alikhlash/assessment-api'

export type CocurricularLevel = components['schemas']['CocurricularLevel']
export type CocurricularClassroom =
  components['schemas']['CocurricularClassroomDto']
export type CocurricularActivity =
  components['schemas']['CocurricularActivityDto']
export type CocurricularStudent =
  components['schemas']['CocurricularStudentDto']
export type CocurricularDetail = components['schemas']['CocurricularDetailDto']
export type CocurricularDimension =
  components['schemas']['CocurricularDimensionDto']
export type CocurricularLevelInput =
  components['schemas']['CocurricularLevelInput']

export const COCURRICULAR_LEVELS: {
  value: CocurricularLevel
  label: string
}[] = [
  { value: 'SB', label: 'Sangat Baik' },
  { value: 'B', label: 'Baik' },
  { value: 'C', label: 'Cukup' },
  { value: 'K', label: 'Perlu Bimbingan' },
]

export function toCocurricularLevel(value: string): CocurricularLevel | null {
  return value === 'SB' || value === 'B' || value === 'C' || value === 'K'
    ? value
    : null
}
