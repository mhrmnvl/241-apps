import {
  academicClient,
  studentClient,
  unwrap,
  unwrapPage,
} from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreateSubjectPayload,
  MyClassroom,
  Subject,
  SubjectRecord,
  UpdateSubjectPayload,
} from '../types'

export const subjectApi = {
  list: (): Promise<Subject[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<Subject>(
        academicClient.GET('/subjects', {
          params: {
            query: { page, limit },
          },
        }),
      ),
    ),

  create: (body: CreateSubjectPayload): Promise<SubjectRecord> =>
    unwrap<SubjectRecord>(academicClient.POST('/subjects', { body })),

  update: (id: string, body: UpdateSubjectPayload): Promise<SubjectRecord> =>
    unwrap<SubjectRecord>(
      academicClient.PATCH('/subjects/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/subjects/{id}', {
        params: { path: { id } },
      }),
    ),

  getMyClassroom: (): Promise<MyClassroom | null> =>
    unwrap<MyClassroom | null>(studentClient.GET('/students/me/classroom')),
}
