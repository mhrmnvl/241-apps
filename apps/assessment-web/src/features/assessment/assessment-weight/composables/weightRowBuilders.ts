import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import {
  gradeIdOf,
  gradeLabelOf,
  type Classroom,
} from '@/features/lookup/classroom'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import type {
  AssessmentWeightRow,
  GradeWeightRow,
  SubjectWeightRow,
} from '../components/weightColumns'
import type { PartWeights } from '../types'

export function buildSubjectWeightRows(
  assignments: TeachingAssignment[],
  classrooms: Map<string, Classroom>,
  subjects: Map<string, string>,
  keyword: string,
): SubjectWeightRow[] {
  const grouped = new Map<
    string,
    { gradeIds: Set<string>; classroomIds: Set<string> }
  >()
  for (const assignment of assignments) {
    const entry = grouped.get(assignment.subjectId) ?? {
      gradeIds: new Set<string>(),
      classroomIds: new Set<string>(),
    }
    entry.gradeIds.add(gradeIdOf(classrooms.get(assignment.classroomId)))
    entry.classroomIds.add(assignment.classroomId)
    grouped.set(assignment.subjectId, entry)
  }
  return [...grouped.entries()]
    .map(([id, entry]) => ({
      id,
      name: subjects.get(id) ?? '-',
      gradeCount: entry.gradeIds.size,
      classroomCount: entry.classroomIds.size,
    }))
    .filter(
      (row) => !keyword || row.name.toLocaleLowerCase('id').includes(keyword),
    )
    .sort((a, b) => a.name.localeCompare(b.name, 'id', { numeric: true }))
}

export function buildGradeWeightRows(
  assignments: TeachingAssignment[],
  classrooms: Map<string, Classroom>,
  keyword: string,
): GradeWeightRow[] {
  const grouped = new Map<string, Set<string>>()
  for (const assignment of assignments) {
    const id = gradeIdOf(classrooms.get(assignment.classroomId))
    const list = grouped.get(id) ?? new Set<string>()
    list.add(assignment.classroomId)
    grouped.set(id, list)
  }
  return [...grouped.entries()]
    .map(([id, classroomIds]) => {
      const first = classrooms.get([...classroomIds][0] ?? '')
      return {
        id,
        name: first ? gradeLabelOf(first) : '-',
        classroomCount: classroomIds.size,
      }
    })
    .filter(
      (row) => !keyword || row.name.toLocaleLowerCase('id').includes(keyword),
    )
    .sort((a, b) => compareGrades(a.name, b.name))
}

export function buildClassroomWeightRows(
  assignments: TeachingAssignment[],
  classrooms: Map<string, Classroom>,
  subjects: Map<string, string>,
  weightsByAssignment: Record<string, PartWeights | null>,
  keyword: string,
): AssessmentWeightRow[] {
  return assignments
    .map((assignment) => {
      const classroom = classrooms.get(assignment.classroomId)
      return {
        id: assignment.id,
        classroomId: assignment.classroomId,
        subjectId: assignment.subjectId,
        classroomCode: classroom?.code ?? classroom?.name ?? '-',
        subjectName: subjects.get(assignment.subjectId) ?? '-',
        weights: weightsByAssignment[assignment.id] ?? null,
      }
    })
    .filter(
      (row) =>
        !keyword || row.classroomCode.toLocaleLowerCase('id').includes(keyword),
    )
    .sort((a, b) => compareGrades(a.classroomCode, b.classroomCode))
}
