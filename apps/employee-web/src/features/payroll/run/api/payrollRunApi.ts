import { employeeClient, unwrap } from '@/shared/api/clients'
import type {
  CreatePayrollRunInput,
  PayrollRun,
  PayrollRunStatus,
  PayslipSummary,
  RecalculatedPayrollRun,
} from '../types'

export const payrollRunApi = {
  list(query?: {
    year?: number
    status?: PayrollRunStatus
  }): Promise<PayrollRun[]> {
    return unwrap(
      employeeClient.GET('/payroll/runs', {
        params: { query },
      }),
    )
  },

  create(body: CreatePayrollRunInput): Promise<PayrollRun> {
    return unwrap(employeeClient.POST('/payroll/runs', { body }))
  },

  get(id: string): Promise<PayrollRun> {
    return unwrap(
      employeeClient.GET('/payroll/runs/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listPayslips(id: string): Promise<PayslipSummary[]> {
    return unwrap(
      employeeClient.GET('/payroll/runs/{id}/payslips', {
        params: { path: { id } },
      }),
    )
  },

  recalculate(id: string): Promise<RecalculatedPayrollRun> {
    return unwrap(
      employeeClient.POST('/payroll/runs/{id}/recalculate', {
        params: { path: { id } },
      }),
    )
  },

  submit(id: string): Promise<PayrollRun> {
    return unwrap(
      employeeClient.POST('/payroll/runs/{id}/submit', {
        params: { path: { id } },
      }),
    )
  },

  approve(id: string): Promise<PayrollRun> {
    return unwrap(
      employeeClient.POST('/payroll/runs/{id}/approve', {
        params: { path: { id } },
      }),
    )
  },
}
