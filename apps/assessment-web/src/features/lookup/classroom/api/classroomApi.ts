import { academicClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { Classroom, ClassroomQueryParams } from '../types'

export const classroomApi = {
  listAll: (params?: ClassroomQueryParams): Promise<Classroom[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        academicClient.GET('/classrooms', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
