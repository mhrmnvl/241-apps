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
    .sort((a, b) =>
      (a.user.profile?.name ?? '').localeCompare(
        b.user.profile?.name ?? '',
        'id',
      ),
    )
}

export function resolveClassroomSupervisorName(
  classroom: Classroom,
  activeSemesterId?: string,
): string | null {
  const supervisors = classroom.classroomSupervisors
  const matched =
    (activeSemesterId
      ? supervisors.find((sup) => sup.semesterId === activeSemesterId)
      : undefined) ?? supervisors[0]
  if (!matched) return null
  return matched.employee?.user?.profile?.name ?? matched.employee?.nip ?? null
}

export function resolveMyClassroomSupervisorName(
  supervisor: MyClassroom['supervisor'],
): string | null {
  return supervisor?.employee?.user?.profile?.name ?? null
}
