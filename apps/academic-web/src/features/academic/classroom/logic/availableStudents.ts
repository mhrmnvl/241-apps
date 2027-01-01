import type { StudentRosterItem } from '@/features/academic/shared/roster/rosterApi'
import type { Classroom, ClassroomEnrollment, MyClassroom } from '../types'

export function filterAvailableStudents(
  activeStudents: readonly StudentRosterItem[],
  semesterEnrollments: readonly ClassroomEnrollment[],
): StudentRosterItem[] {
  const enrolledStudentIds = new Set(
    semesterEnrollments.map((enrollment) => enrollment.studentId),
  )
  return activeStudents
    .filter((student) => !enrolledStudentIds.has(student.id))
    .sort((a, b) => (a.name ?? '').localeCompare(b.name ?? '', 'id'))
}

export function resolveClassroomSupervisorName(
  classroom: Classroom,
): string | null {
  const employee = classroom.classroomSupervisors[0]?.employee
  return employee?.user?.profile?.name ?? employee?.nip ?? null
}

export function resolveMyClassroomSupervisorName(
  supervisor: MyClassroom['supervisor'],
): string | null {
  return supervisor?.employee?.user?.profile?.name ?? null
}
