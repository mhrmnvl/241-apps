import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import type { Classroom } from '@/features/lookup/classroom'
import type { Subject } from '@/features/lookup/subject'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
  EVERY_SUBJECT,
  type TeachingAssignment,
} from '@/features/lookup/teaching-assignment'
import {
  buildGradeFilterOptions,
  compareAssessmentItems,
  gradeIdOf,
  isTypeInCategory,
  type AssessmentCategory,
} from '../constants/category'
import type { AssessmentItem } from '../types'

export function buildScopeOptions(
  assignments: TeachingAssignment[],
  classrooms: Classroom[],
  subjects: Subject[],
  gradeId: string,
  classroomId: string,
): {
  gradeOptions: FilterOption[]
  classroomOptions: FilterOption[]
  subjectOptions: FilterOption[]
} {
  const classroomMap = new Map(classrooms.map((c) => [c.id, c]))
  const assignedClassrooms = new Set(assignments.map((a) => a.classroomId))
  const gradeOptions = buildGradeFilterOptions(classrooms, assignedClassrooms)
  const classroomOptions = classrooms
    .filter(
      (c) =>
        assignedClassrooms.has(c.id) &&
        (gradeId === EVERY_GRADE || gradeIdOf(c) === gradeId),
    )
    .map((c) => ({ value: c.id, label: c.code ?? '-' }))
  const allowedSubjects = new Set(
    assignments
      .filter(
        (a) =>
          (gradeId === EVERY_GRADE ||
            gradeIdOf(classroomMap.get(a.classroomId)) === gradeId) &&
          (classroomId === EVERY_CLASSROOM || a.classroomId === classroomId),
      )
      .map((a) => a.subjectId),
  )
  const subjectOptions = subjects
    .filter((s) => allowedSubjects.has(s.id))
    .map((s) => ({ value: s.id, label: s.name }))
  return { gradeOptions, classroomOptions, subjectOptions }
}

export function filterMatchingAssignments(
  assignments: TeachingAssignment[],
  classrooms: Classroom[],
  gradeId: string,
  classroomId: string,
  subjectId: string,
): TeachingAssignment[] {
  const classroomMap = new Map(classrooms.map((c) => [c.id, c]))
  return assignments.filter(
    (a) =>
      (gradeId === EVERY_GRADE ||
        gradeIdOf(classroomMap.get(a.classroomId)) === gradeId) &&
      (classroomId === EVERY_CLASSROOM || a.classroomId === classroomId) &&
      (subjectId === EVERY_SUBJECT || a.subjectId === subjectId),
  )
}

export function resolveAssessmentWaitingMessage(params: {
  relatedLoading: boolean
  selectedSemesterId: string | null
  semestersCount: number
  assignmentsCount: number
  isSelectionComplete: boolean
  matchingCount: number
}): string | null {
  if (params.relatedLoading) return null
  if (!params.selectedSemesterId) {
    return params.semestersCount === 0
      ? 'Belum ada semester aktif. Aktifkan satu lewat menu Periode Akademik.'
      : 'Pilih tahun ajaran dan semester terlebih dahulu.'
  }
  if (params.assignmentsCount === 0) {
    return 'Tidak ada jadwal mengajar pada semester yang dipilih.'
  }
  if (!params.isSelectionComplete) {
    return 'Pilih tingkat, kelas, dan mata pelajaran terlebih dahulu.'
  }
  if (params.matchingCount === 0) {
    return 'Tidak ada jadwal mengajar pada semester atau filter yang dipilih.'
  }
  return null
}

export function filterAndSortAssessmentItems(params: {
  items: AssessmentItem[]
  category: AssessmentCategory | undefined
  search: string
  assignments: TeachingAssignment[]
  subjectById: Map<string, string>
  classroomById: Map<string, string>
}): AssessmentItem[] {
  const subjectName = (item: AssessmentItem): string => {
    const ta = params.assignments.find(
      (a) => a.id === item.teachingAssignmentId,
    )
    return (
      item.teachingAssignment?.subject?.name ??
      (ta ? params.subjectById.get(ta.subjectId) : undefined) ??
      '-'
    )
  }
  const classroomName = (item: AssessmentItem): string => {
    const ta = params.assignments.find(
      (a) => a.id === item.teachingAssignmentId,
    )
    return (
      item.teachingAssignment?.classroom?.code ??
      item.teachingAssignment?.classroom?.name ??
      (ta ? params.classroomById.get(ta.classroomId) : undefined) ??
      '-'
    )
  }
  const byCategory = params.items.filter((item) =>
    isTypeInCategory(item.type, params.category),
  )
  const keyword = params.search.trim().toLocaleLowerCase('id')
  const matched = keyword
    ? byCategory.filter(
        (item) =>
          item.name.toLocaleLowerCase('id').includes(keyword) ||
          subjectName(item).toLocaleLowerCase('id').includes(keyword) ||
          classroomName(item).toLocaleLowerCase('id').includes(keyword),
      )
    : byCategory
  return [...matched].sort(
    (left, right) =>
      (right.assessmentDate ?? '').localeCompare(left.assessmentDate ?? '') ||
      compareAssessmentItems(left, right, subjectName, classroomName),
  )
}
