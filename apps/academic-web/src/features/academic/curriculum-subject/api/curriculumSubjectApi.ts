import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  BulkCreateCurriculumSubjectsResult,
  BulkUpdateCurriculumSubjectsResult,
  CreateCurriculumSubjectPayload,
  CurriculumSubject,
  CurriculumSubjectChange,
  SubjectOption,
} from '../types'

export const curriculumSubjectApi = {
  list: (curriculumId: string): Promise<CurriculumSubject[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<CurriculumSubject>(
        academicClient.GET('/curriculum-subjects', {
          params: { query: { curriculumId, page, limit } },
        }),
      ),
    ),

  listSubjects: (): Promise<SubjectOption[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<SubjectOption>(
        academicClient.GET('/subjects', {
          params: { query: { page, limit } },
        }),
      ),
    ),

  bulkCreate: (
    items: CreateCurriculumSubjectPayload[],
  ): Promise<BulkCreateCurriculumSubjectsResult> =>
    unwrap<BulkCreateCurriculumSubjectsResult>(
      academicClient.POST('/curriculum-subjects/bulk', {
        body: { items },
      }),
    ),

  bulkUpdate: (
    items: CurriculumSubjectChange[],
  ): Promise<BulkUpdateCurriculumSubjectsResult> =>
    unwrap<BulkUpdateCurriculumSubjectsResult>(
      academicClient.PATCH('/curriculum-subjects/bulk', { body: { items } }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/curriculum-subjects/{id}', {
        params: { path: { id } },
      }),
    ),
}
