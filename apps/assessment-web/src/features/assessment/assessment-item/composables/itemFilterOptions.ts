import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import type { Classroom } from '@/features/lookup/classroom'
import type { Subject } from '@/features/lookup/subject'
import {
  EVERY_CLASSROOM,
  EVERY_GRADE,
  EVERY_SUBJECT,
  type TeachingAssignment,
} from '@/features/lookup/teaching-assignment'
import { buildGradeFilterOptions, gradeIdOf } from '../constants/category'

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
