import { semesterLabel } from '@mts241alikhlash/web-shared/constants/labels'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import type { Semester } from '../types'

const isOdd = (semester: Semester) =>
  semesterLabel(semester.type.name) === 'Ganjil'

export function getRolloverSourceSemesters(
  semesters: readonly Semester[],
): Semester[] {
  return semesters.filter(isOdd)
}

export function getRolloverTargetSemesters(
  semesters: readonly Semester[],
  sourceSemesterId: string | null | undefined,
): Semester[] {
  if (!sourceSemesterId) return []

  const source = semesters.find((s) => s.id === sourceSemesterId)
  if (!source) return []

  return semesters.filter(
    (s) =>
      semesterLabel(s.type.name) === 'Genap' &&
      s.academicYearId === source.academicYearId,
  )
}

export function resolveDefaultRolloverPair(semesters: readonly Semester[]): {
  sourceSemesterId: string
  targetSemesterId: string
} {
  const sourceOptions = getRolloverSourceSemesters(semesters)
  if (sourceOptions.length === 0) {
    return { sourceSemesterId: '', targetSemesterId: '' }
  }

  const activeOdd = semesters.find((s) => s.isActive && isOdd(s))

  const activeSemester = findActive(semesters)
  const sameYearOdd = activeSemester
    ? semesters.find(
        (s) => s.academicYearId === activeSemester.academicYearId && isOdd(s),
      )
    : undefined

  const defaultSource = activeOdd ?? sameYearOdd ?? sourceOptions[0]
  const sourceSemesterId = defaultSource?.id ?? ''

  const targetOptions = getRolloverTargetSemesters(semesters, sourceSemesterId)
  const targetSemesterId = targetOptions[0]?.id ?? ''

  return { sourceSemesterId, targetSemesterId }
}
