import { studentClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { StudentRef, StudentRefQuery } from '../types'

export const studentApi = {
  listAll: (params?: StudentRefQuery): Promise<StudentRef[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        studentClient.GET('/students/options', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
