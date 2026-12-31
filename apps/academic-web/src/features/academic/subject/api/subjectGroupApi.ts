import { academicClient, unwrap } from '@/shared/api/clients'
import type { SubjectGroup, SubjectOrder } from '../types'

export const subjectGroupApi = {
  list: (): Promise<SubjectGroup[]> =>
    unwrap<SubjectGroup[]>(academicClient.GET('/subject-groups')),

  create: (name: string): Promise<SubjectGroup> =>
    unwrap<SubjectGroup>(
      academicClient.POST('/subject-groups', { body: { name } }),
    ),

  rename: (id: string, name: string): Promise<SubjectGroup> =>
    unwrap<SubjectGroup>(
      academicClient.PATCH('/subject-groups/{id}', {
        params: { path: { id } },
        body: { name },
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/subject-groups/{id}', {
        params: { path: { id } },
      }),
    ),

  saveOrder: (body: SubjectOrder): Promise<void> =>
    unwrap<void>(academicClient.PUT('/subject-groups/order', { body })),
}
