import { academicClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { Semester, SemesterQueryParams } from '../types'

export const semesterApi = {
  listAll: (params?: SemesterQueryParams): Promise<Semester[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage(
        academicClient.GET('/semesters', {
          params: { query: { ...params, page, limit } },
        }),
      ),
    ),
}
