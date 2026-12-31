import { assessmentClient, unwrap } from '@/shared/api/clients'
import type { EmptyTeachingAssignmentList } from '../types'

export const emptyTeachingAssignmentApi = {
  list: (
    semesterId: string | null,
    signal: AbortSignal,
  ): Promise<EmptyTeachingAssignmentList> =>
    unwrap(
      assessmentClient.GET('/empty-teaching-assignments', {
        params: { query: { semesterId: semesterId ?? undefined } },
        signal,
      }),
    ),

  delete: (id: string, semesterId: string, version: string): Promise<void> =>
    unwrap(
      assessmentClient.DELETE('/empty-teaching-assignments/{id}', {
        params: { path: { id }, query: { semesterId, version } },
      }),
    ),
}
