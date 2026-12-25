import { employeeClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CreateEmploymentTypeInput,
  EmploymentType,
  EmploymentTypeQuery,
  UpdateEmploymentTypeInput,
} from '../types'

export const employmentTypeApi = {
  list: (query?: EmploymentTypeQuery) =>
    unwrapPage<EmploymentType>(
      employeeClient.GET('/employment-types', { params: { query } }),
    ),

  listAll: () =>
    fetchAllPages<EmploymentType>((page, limit) =>
      employmentTypeApi.list({ page, limit }),
    ),

  create: (body: CreateEmploymentTypeInput) =>
    unwrap<EmploymentType>(employeeClient.POST('/employment-types', { body })),

  update: (id: string, body: UpdateEmploymentTypeInput) =>
    unwrap<EmploymentType>(
      employeeClient.PATCH('/employment-types/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: async (id: string) => {
    const res = await employeeClient.DELETE('/employment-types/{id}', {
      params: { path: { id } },
    })
    if (!res.response.ok) {
      await unwrap(Promise.resolve(res))
    }
  },
}
