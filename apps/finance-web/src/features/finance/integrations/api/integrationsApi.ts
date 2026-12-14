import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  AdmissionPaymentIntegrationItem,
  ListAdmissionPaymentsQuery,
  ListPayrollRunsQuery,
  PayrollRunIntegrationItem,
  PostAdmissionPaymentsPayload,
  PostAdmissionPaymentsResult,
  PostPayrollRunPayload,
  PostPayrollRunResult,
} from '../../shared/types'

export const integrationsApi = {
  listAdmissionPayments(query?: ListAdmissionPaymentsQuery) {
    return unwrap<AdmissionPaymentIntegrationItem[]>(
      financeClient.GET('/finance-integrations/admission-payments', {
        params: { query },
      }),
    )
  },
  postAdmissionPayments(body: PostAdmissionPaymentsPayload) {
    return unwrap<PostAdmissionPaymentsResult>(
      financeClient.POST('/finance-integrations/admission-payments/post', {
        body,
      }),
    )
  },
  listPayrollRuns(query?: ListPayrollRunsQuery) {
    return unwrap<PayrollRunIntegrationItem[]>(
      financeClient.GET('/finance-integrations/payroll-runs', {
        params: { query },
      }),
    )
  },
  postPayrollRun(body: PostPayrollRunPayload) {
    return unwrap<PostPayrollRunResult>(
      financeClient.POST('/finance-integrations/payroll-runs/post', {
        body,
      }),
    )
  },
}
