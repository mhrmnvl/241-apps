import { studentClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { StudentEnrollment, StudentEnrollmentQueryParams } from '../types'

export const studentEnrollmentApi = {
  listAll: (
    params?: StudentEnrollmentQueryParams,
  ): Promise<StudentEnrollment[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        studentClient.GET('/student-enrollments', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
