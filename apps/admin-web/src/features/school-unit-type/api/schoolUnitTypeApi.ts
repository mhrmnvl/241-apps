import { identityClient, unwrap } from '@/shared/api/clients'
import type {
  CreateSchoolUnitTypePayload,
  SchoolUnitTypeDeleted,
  SchoolUnitTypeItem,
  UpdateSchoolUnitTypePayload,
} from '../types'

export const schoolUnitTypeApi = {
  list: () =>
    unwrap<SchoolUnitTypeItem[]>(identityClient.GET('/school-unit-types')),

  create: (body: CreateSchoolUnitTypePayload) =>
    unwrap<SchoolUnitTypeItem>(
      identityClient.POST('/school-unit-types', { body }),
    ),

  update: (id: string, body: UpdateSchoolUnitTypePayload) =>
    unwrap<SchoolUnitTypeItem>(
      identityClient.PATCH('/school-unit-types/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string): Promise<void> => {
    await unwrap<SchoolUnitTypeDeleted>(
      identityClient.DELETE('/school-unit-types/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
