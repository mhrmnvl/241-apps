import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import type { SchoolIdentity } from '@mts241alikhlash/platform/profile'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import {
  academicClient,
  employeeClient,
  studentClient,
  unwrap,
  unwrapPage,
} from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'

async function soft<T>(request: Promise<T>): Promise<T | null> {
  try {
    return await request
  } catch {
    return null
  }
}

export async function schoolIdentityProvider({
  isOwnProfile,
}: {
  isOwnProfile: boolean
}): Promise<SchoolIdentity | null> {
  if (!isOwnProfile) return null

  const permissions = useAuthStore().user?.permissions ?? []
  if (
    permissions.includes('classrooms.read-own') &&
    !permissions.includes('students.read')
  ) {
    const classroom = await soft(
      unwrap(studentClient.GET('/students/me/classroom')),
    )
    if (!classroom?.classroom) return null
    return {
      className: classroom.classroom.displayName ?? classroom.classroom.code,
      gradeLevel: classroom.classroom.grade?.name ?? undefined,
      supervisorName:
        classroom.supervisor?.employee?.user?.profile?.name ?? undefined,
    }
  }

  const [employee, assignments] = await Promise.all([
    soft(unwrap(employeeClient.GET('/employees/me'))),
    soft(
      fetchAllPages((page, limit) =>
        unwrapPage(
          academicClient.GET('/teaching-assignments/me', {
            params: { query: { page, limit } },
          }),
        ),
      ),
    ),
  ])

  if (!employee && !assignments?.length) return null

  const positions = employee?.positions ?? []
  const primary =
    positions.find((position) => position.isPrimary) ?? positions[0]
  const extras = positions
    .filter((position) => position !== primary)
    .map((position) => position.position.name)
    .filter((name) => name.length > 0)

  const subjects = [
    ...new Set(
      (assignments ?? [])
        .map((assignment) => assignment.subject.name)
        .filter((name) => name.length > 0),
    ),
  ]

  const formattedHireDate = primary?.hireDate
    ? formatDate(primary.hireDate, 'long')
    : undefined

  return {
    employmentStatus: employee?.employmentType.name ?? undefined,
    primaryPosition: primary?.position.name ?? undefined,
    additionalDuties: extras.length > 0 ? extras.join(', ') : undefined,
    positionCategory: primary?.position.category.name ?? undefined,
    hireDate: formattedHireDate === '-' ? undefined : formattedHireDate,
    taughtSubjects: subjects.length > 0 ? subjects.join(', ') : undefined,
  }
}
