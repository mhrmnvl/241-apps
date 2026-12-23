import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import {
  assessmentClient,
  unwrap,
  unwrapPage,
  unwrapVoid,
} from '@/shared/api/clients'
import type {
  AssessmentItem,
  AssessmentType,
  CreateAssessmentItemRequest,
  UpdateAssessmentItemRequest,
} from '../types'

const ASSIGNMENT_CHUNK_SIZE = 40

export interface AssessmentItemQueryParams {
  page?: number
  limit?: number
  teachingAssignmentId?: string
  teachingAssignmentIds?: string[]
  type?: AssessmentType
}

export const assessmentItemApi = {
  list: (params?: AssessmentItemQueryParams) =>
    unwrapPage(
      assessmentClient.GET('/assessment-items', {
        params: { query: params },
      }),
    ),

  create: (body: CreateAssessmentItemRequest): Promise<AssessmentItem> =>
    unwrap(assessmentClient.POST('/assessment-items', { body })),

  update: (
    id: string,
    body: UpdateAssessmentItemRequest,
  ): Promise<AssessmentItem> =>
    unwrap(
      assessmentClient.PATCH('/assessment-items/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  delete: (id: string): Promise<void> =>
    unwrapVoid(
      assessmentClient.DELETE('/assessment-items/{id}', {
        params: { path: { id } },
      }),
    ),
}

export async function fetchItemsForAssignments(
  teachingAssignmentIds: readonly string[],
): Promise<AssessmentItem[]> {
  if (teachingAssignmentIds.length === 0) return []
  if (teachingAssignmentIds.length === 1) {
    return fetchAllPages((page, limit) =>
      assessmentItemApi.list({
        teachingAssignmentId: teachingAssignmentIds[0],
        page,
        limit,
      }),
    )
  }
  const chunks: string[][] = []
  for (
    let i = 0;
    i < teachingAssignmentIds.length;
    i += ASSIGNMENT_CHUNK_SIZE
  ) {
    chunks.push(teachingAssignmentIds.slice(i, i + ASSIGNMENT_CHUNK_SIZE))
  }
  const pages = await Promise.all(
    chunks.map((chunk) =>
      fetchAllPages((page, limit) =>
        assessmentItemApi.list({ teachingAssignmentIds: chunk, page, limit }),
      ),
    ),
  )
  return pages.flat()
}
