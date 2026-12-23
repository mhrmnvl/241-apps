import type { components as HrComponents } from '@mts241alikhlash/hr-api'
import type { components as StudentComponents } from '@mts241alikhlash/student-api'
import { hrClient, studentClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'

export type StudentRosterItem = StudentComponents['schemas']['StudentOptionDto']
export type EmployeeRosterItem = HrComponents['schemas']['EmployeeOptionDto']

export const studentRosterApi = {
  list: (params?: {
    isActive?: boolean
    search?: string
    classroomId?: string
    semesterId?: string
  }): Promise<StudentRosterItem[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<StudentRosterItem>(
        studentClient.GET('/students/options', {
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
        hrClient.GET('/employees/options', {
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
