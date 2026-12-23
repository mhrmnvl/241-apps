import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  BulkCreateCurriculumSubjectsResult,
  CreateCurriculumSubjectPayload,
  CurriculumSubject,
  SubjectOption,
  UpdateCurriculumSubjectPayload,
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

  create: (body: CreateCurriculumSubjectPayload): Promise<CurriculumSubject> =>
    unwrap<CurriculumSubject>(
      academicClient.POST('/curriculum-subjects', { body }),
    ),

  bulkCreate: (
    items: CreateCurriculumSubjectPayload[],
  ): Promise<BulkCreateCurriculumSubjectsResult> =>
    unwrap<BulkCreateCurriculumSubjectsResult>(
      academicClient.POST('/curriculum-subjects/bulk', {
        body: { items },
      }),
    ),

  update: (
    id: string,
    body: UpdateCurriculumSubjectPayload,
  ): Promise<CurriculumSubject> =>
    unwrap<CurriculumSubject>(
      academicClient.PATCH('/curriculum-subjects/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/curriculum-subjects/{id}', {
        params: { path: { id } },
      }),
    ),
}
