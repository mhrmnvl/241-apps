import { studentClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@/shared/api/fetchAllPages'
import type { StudentRef, StudentRefQuery } from '../types'

export const studentApi = {
  listAll: (params?: StudentRefQuery): Promise<StudentRef[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        studentClient.GET('/students', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
