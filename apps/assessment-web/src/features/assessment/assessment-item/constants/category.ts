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

export function summarizeGradingStatus(items: AssessmentItem[]): {
  doneCount: number
  label: string
  variant: BadgeVariants['variant']
} {
  const withStudents = items.filter((item) => (item.studentCount ?? 0) > 0)
  if (withStudents.length === 0) {
    return { doneCount: 0, label: 'Belum Ada Siswa', variant: 'outline' }
  }
  const doneCount = withStudents.filter(
    (item) => (item.gradedCount ?? 0) >= (item.studentCount ?? 0),
  ).length
  if (doneCount === items.length) {
    return { doneCount, label: 'Selesai', variant: 'success' }
  }
  const hasAnyScore = withStudents.some((item) => (item.gradedCount ?? 0) > 0)
  if (hasAnyScore) {
    return { doneCount, label: 'Belum Selesai', variant: 'warning' }
  }
  return { doneCount: 0, label: 'Belum Dinilai', variant: 'destructive' }
}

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
