import { hrClient, unwrap } from '@/shared/api/clients'
import type { CreateSalaryAssignmentInput, SalaryAssignment } from '../types'

export const salaryAssignmentApi = {
  listByUser(userId: string): Promise<SalaryAssignment[]> {
    return unwrap(
      hrClient.GET('/payroll/assignments', {
        params: { query: { userId } },
      }),
    )
  },

  create(body: CreateSalaryAssignmentInput): Promise<SalaryAssignment> {
    return unwrap(hrClient.POST('/payroll/assignments', { body }))
  },

  remove(id: string): Promise<SalaryAssignment> {
    return unwrap(
      hrClient.DELETE('/payroll/assignments/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
