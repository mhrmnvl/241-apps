import { academicClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  TeachingAssignment,
  TeachingAssignmentQueryParams,
} from '../types'

export const teachingAssignmentApi = {
  listAll: (
    params?: TeachingAssignmentQueryParams,
  ): Promise<TeachingAssignment[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        academicClient.GET('/teaching-assignments', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),

  listMine: (
    params?: Omit<TeachingAssignmentQueryParams, 'employeeId'>,
  ): Promise<TeachingAssignment[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        academicClient.GET('/teaching-assignments/me', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
