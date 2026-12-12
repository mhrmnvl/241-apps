import { hrClient, unwrap } from '@/shared/api/clients'
import type { PayslipDetail } from '../types'

export const payslipApi = {
  mine(query?: { year?: number; month?: number }): Promise<PayslipDetail> {
    return unwrap(
      hrClient.GET('/payroll/payslips/me', {
        params: { query },
      }),
    )
  },

  getById(id: string): Promise<PayslipDetail> {
    return unwrap(
      hrClient.GET('/payroll/payslips/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
