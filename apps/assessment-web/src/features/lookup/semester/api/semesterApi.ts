import { academicClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@/shared/api/fetchAllPages'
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
