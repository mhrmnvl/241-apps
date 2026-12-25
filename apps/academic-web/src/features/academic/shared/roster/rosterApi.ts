import type { components as EmployeeComponents } from '@mts241alikhlash/employee-api'
import type { components as StudentComponents } from '@mts241alikhlash/student-api'
import { employeeClient, studentClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'

export type StudentRosterItem = StudentComponents['schemas']['StudentDto']
export type EmployeeRosterItem = EmployeeComponents['schemas']['EmployeeDto']

export const studentRosterApi = {
  list: (params?: {
    isActive?: boolean
    search?: string
    classroomId?: string
    semesterId?: string
  }): Promise<StudentRosterItem[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<StudentRosterItem>(
        studentClient.GET('/students', {
          params: {
            query: {
              page,
              limit,
              ...(params?.isActive !== undefined
                ? { isActive: params.isActive }
                : {}),
              ...(params?.search ? { search: params.search } : {}),
              ...(params?.classroomId
                ? { classroomId: params.classroomId }
                : {}),
              ...(params?.semesterId ? { semesterId: params.semesterId } : {}),
            },
          },
        }),
      ),
    ),
}

export const employeeRosterApi = {
  list: (params?: {
    isActive?: boolean
    search?: string
  }): Promise<EmployeeRosterItem[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<EmployeeRosterItem>(
        employeeClient.GET('/employees', {
          params: {
            query: {
              page,
              limit,
              ...(params?.isActive !== undefined
                ? { isActive: params.isActive }
                : {}),
              ...(params?.search ? { search: params.search } : {}),
            },
          },
        }),
      ),
    ),
}
