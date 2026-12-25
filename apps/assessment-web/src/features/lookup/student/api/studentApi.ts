import { studentClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { StudentRef, StudentRefQuery } from '../types'

export const studentApi = {
  count: async (params: StudentRefQuery): Promise<number> => {
    const { meta } = await unwrapPage(
      studentClient.GET('/students', {
        params: { query: { ...params, page: 1, limit: 1 } },
      }),
    )
    return meta.total
  },

  listAll: (params?: StudentRefQuery): Promise<StudentRef[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        studentClient.GET('/students/options', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
