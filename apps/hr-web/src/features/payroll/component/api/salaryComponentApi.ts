import { hrClient, unwrap } from '@/shared/api/clients'
import type {
  CreateSalaryComponentInput,
  SalaryComponent,
  UpdateSalaryComponentInput,
} from '../types'

export const salaryComponentApi = {
  list(includeInactive = true): Promise<SalaryComponent[]> {
    return unwrap(
      hrClient.GET('/payroll/components', {
        params: { query: { includeInactive } },
      }),
    )
  },

  create(body: CreateSalaryComponentInput): Promise<SalaryComponent> {
    return unwrap(hrClient.POST('/payroll/components', { body }))
  },

  update(
    id: string,
    body: UpdateSalaryComponentInput,
  ): Promise<SalaryComponent> {
    return unwrap(
      hrClient.PATCH('/payroll/components/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string): Promise<SalaryComponent> {
    return unwrap(
      hrClient.DELETE('/payroll/components/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
