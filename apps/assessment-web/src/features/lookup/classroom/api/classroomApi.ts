import { academicClient, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@/shared/api/fetchAllPages'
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
