import type {
  ListAdmissionPaymentsQuery,
  ListPayrollRunsQuery,
  PostAdmissionPaymentsPayload,
  PostPayrollRunPayload,
} from '../../shared/types'
import { integrationsApi } from '../api/integrationsApi'

export const integrationsService = {
  listAdmissionPayments(query?: ListAdmissionPaymentsQuery) {
    return integrationsApi.listAdmissionPayments(query)
  },
  postAdmissionPayments(body: PostAdmissionPaymentsPayload) {
    return integrationsApi.postAdmissionPayments(body)
  },
  listPayrollRuns(query?: ListPayrollRunsQuery) {
    return integrationsApi.listPayrollRuns(query)
  },
  postPayrollRun(body: PostPayrollRunPayload) {
    return integrationsApi.postPayrollRun(body)
  },
}
