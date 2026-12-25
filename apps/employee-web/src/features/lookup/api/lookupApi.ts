import type { components as EmployeeSchemas } from '@mts241alikhlash/employee-api'
import type { components as StudentSchemas } from '@mts241alikhlash/student-api'
import { employeeClient, studentClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { PersonOption } from '../types'

type EmployeeOption = EmployeeSchemas['schemas']['EmployeeOptionDto']
type StudentOption = StudentSchemas['schemas']['StudentOptionDto']

export const lookupApi = {
  async listEmployees(): Promise<PersonOption[]> {
    const rows = await fetchAllPages<EmployeeOption>((page, limit) =>
      unwrapPage<EmployeeOption>(
        employeeClient.GET('/employees/options', {
          params: { query: { isActive: true, page, limit } },
        }),
      ),
    )
    return rows
      .filter((emp) => Boolean(emp.username))
      .map((emp) => ({
        userId: emp.userId,
        name: emp.name ?? emp.username ?? 'Tanpa nama',
        username: emp.nip ?? emp.username ?? '-',
      }))
  },

  async listStudents(): Promise<PersonOption[]> {
    const rows = await fetchAllPages<StudentOption>((page, limit) =>
      unwrapPage<StudentOption>(
        studentClient.GET('/students/options', {
          params: { query: { isActive: true, page, limit } },
        }),
      ),
    )
    return rows.map((student) => ({
      userId: student.userId,
      name: student.name ?? student.username,
      username: student.username,
    }))
  },
}
