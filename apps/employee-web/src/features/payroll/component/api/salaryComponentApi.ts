import { employeeClient, unwrap } from '@/shared/api/clients'
import type {
  CreateSalaryComponentInput,
  SalaryComponent,
  UpdateSalaryComponentInput,
} from '../types'

export const salaryComponentApi = {
  list(includeInactive = true): Promise<SalaryComponent[]> {
    return unwrap(
      employeeClient.GET('/payroll/components', {
        params: { query: { includeInactive } },
      }),
    )
  },

  create(body: CreateSalaryComponentInput): Promise<SalaryComponent> {
    return unwrap(employeeClient.POST('/payroll/components', { body }))
  },

  update(
    id: string,
    body: UpdateSalaryComponentInput,
  ): Promise<SalaryComponent> {
    return unwrap(
      employeeClient.PATCH('/payroll/components/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string): Promise<SalaryComponent> {
    return unwrap(
      employeeClient.DELETE('/payroll/components/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
