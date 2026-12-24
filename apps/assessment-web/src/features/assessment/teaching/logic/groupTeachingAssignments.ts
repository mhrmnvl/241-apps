import { semesterLabel } from '@mts241alikhlash/web-shared/constants/labels'
import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import type { Semester } from '@/features/lookup/semester'

export interface TeachingSubjectGroup {
  subjectId: string
  subjectName: string
  subjectCode: string | null
  assignments: TeachingAssignment[]
}

export function classroomLabel(assignment: TeachingAssignment): string {
  const code = assignment.classroom?.code?.trim()
  if (code) return code
  const name = assignment.classroom?.name?.trim()
  if (name) return name
  return 'Kelas'
}

export function teachingSidebarClassLabel(
  assignment: TeachingAssignment,
): string {
  const cls = classroomLabel(assignment)
  const level = assignment.classroom?.grade?.level
  if (level !== undefined && level !== null) {
    return `Tingkat ${level} - Kelas ${cls}`
  }
  const gradeName = assignment.classroom?.grade?.name?.trim()
  if (gradeName) return `${gradeName} - Kelas ${cls}`
  return `Kelas ${cls}`
}

export function gradeLevelOf(assignment: TeachingAssignment): number {
  return assignment.classroom?.grade?.level ?? Number.MAX_SAFE_INTEGER
}

export function gradeNameOf(assignment: TeachingAssignment): string {
  return (
    assignment.classroom?.grade?.name ??
    (assignment.classroom?.grade?.level
      ? `Kelas ${assignment.classroom.grade.level}`
      : '-')
  )
}

export function teacherNameOf(assignment: TeachingAssignment): string {
  const user = assignment.employee?.user
  const profileName = user?.profile?.name?.trim()
  if (profileName) return profileName
  return user?.username?.trim() || '-'
}

export function semesterLabelOf(semester: Semester): string {
  const year = semester.academicYear?.name ?? ''
  const type = semesterLabel(semester.type?.name)
  return year ? `${year} — ${type}` : type
}

export function compareAssignmentsByClass(
  left: TeachingAssignment,
  right: TeachingAssignment,
): number {
  return (
    gradeLevelOf(left) - gradeLevelOf(right) ||
    compareGrades(classroomLabel(left), classroomLabel(right)) ||
    teacherNameOf(left).localeCompare(teacherNameOf(right), 'id')
  )
}

export function groupTeachingAssignmentsBySubject(
  assignments: readonly TeachingAssignment[],
): TeachingSubjectGroup[] {
  const map = new Map<string, TeachingSubjectGroup>()
  for (const assignment of assignments) {
    const subjectId = assignment.subjectId
    const existing = map.get(subjectId)
    if (existing) {
      existing.assignments.push(assignment)
    } else {
      map.set(subjectId, {
        subjectId,
        subjectName: assignment.subject?.name ?? 'Mata Pelajaran',
        subjectCode: assignment.subject?.code ?? null,
        assignments: [assignment],
      })
    }
  }
  const groups = Array.from(map.values())
  for (const group of groups) {
    group.assignments.sort(compareAssignmentsByClass)
  }
  groups.sort((left, right) =>
    left.subjectName.localeCompare(right.subjectName, 'id', { numeric: true }),
  )
  return groups
}
