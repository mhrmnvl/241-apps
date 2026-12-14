import { academicClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@/shared/api/fetchAllPages'
import type { Subject, SubjectQueryParams } from '../types'

export const subjectApi = {
  listAll: (params?: SubjectQueryParams): Promise<Subject[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        academicClient.GET('/subjects', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
