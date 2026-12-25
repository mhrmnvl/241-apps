import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import type { BadgeVariants } from '@mts241alikhlash/ui/badge'
import {
  ASSESSMENT_TYPES,
  type AssessmentItem,
  type AssessmentType,
} from '../types'

export {
  buildGradeFilterOptions,
  gradeIdOf,
  gradeLabelOf,
  gradeLevelOf,
} from '@/features/lookup/classroom'

export const ASSESSMENT_TYPE_LABELS: Record<AssessmentType, string> = {
  DAILY: 'Harian',
  ASSIGNMENT: 'Tugas',
  PRACTICAL: 'Praktikum',
  MIDTERM: 'ASTS',
  FINAL: 'ASAS',
}

export const ASSESSMENT_TYPE_ORDER: Record<AssessmentType, number> = {
  DAILY: 0,
  ASSIGNMENT: 1,
  PRACTICAL: 2,
  MIDTERM: 3,
  FINAL: 4,
}

export { ASSESSMENT_TYPES }

export function isAssessmentType(value: string): value is AssessmentType {
  return value in ASSESSMENT_TYPE_ORDER
}

export function assessmentTypeLabel(type: string): string {
  return isAssessmentType(type) ? ASSESSMENT_TYPE_LABELS[type] : type
}

export type AssessmentCategory = 'CLASSWORK' | 'EXAM'

export interface ClassroomOption {
  id: string
  name?: string | null
  code?: string | null
  gradeId?: string | null
  grade?: { level?: number; name: string } | null
  classroomLevelId?: string | null
  classroomLevel?: { level?: number; name: string } | null
}

export const CATEGORY_TYPES: Record<AssessmentCategory, AssessmentType[]> = {
  CLASSWORK: ['DAILY', 'ASSIGNMENT', 'PRACTICAL'],
  EXAM: ['MIDTERM', 'FINAL'],
}

export const GRADING_STATUS_BADGES = {
  NO_STUDENTS: { label: 'Belum Ada Siswa', variant: 'outline' },
  NOT_STARTED: { label: 'Belum Dinilai', variant: 'destructive' },
  IN_PROGRESS: { label: 'Belum Selesai', variant: 'warning' },
  COMPLETED: { label: 'Selesai', variant: 'success' },
} satisfies Record<
  NonNullable<AssessmentItem['gradingStatus']>,
  { label: string; variant: BadgeVariants['variant'] }
>

export function compareAssessmentItems(
  left: AssessmentItem,
  right: AssessmentItem,
  subjectName: (item: AssessmentItem) => string,
  classroomName: (item: AssessmentItem) => string,
): number {
  return (
    ASSESSMENT_TYPE_ORDER[left.type] - ASSESSMENT_TYPE_ORDER[right.type] ||
    subjectName(left).localeCompare(subjectName(right), 'id', {
      numeric: true,
    }) ||
    compareGrades(classroomName(left), classroomName(right)) ||
    left.name.localeCompare(right.name, 'id', { numeric: true })
  )
}

export function isTypeInCategory(
  type: AssessmentType,
  category?: AssessmentCategory,
): boolean {
  if (!category) return true
  return CATEGORY_TYPES[category].includes(type)
}

export function categoryFromRoute(
  meta: Record<string, unknown> | undefined,
): AssessmentCategory | undefined {
  if (meta?.category === 'CLASSWORK' || meta?.category === 'EXAM') {
    return meta.category
  }
  return undefined
}
