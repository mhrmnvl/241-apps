import {
  unwrap,
  unwrapBlob,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  BudgetPlanItem,
  BudgetRealizationResponse,
  CreateBudgetPlanPayload,
  ListBudgetsQuery,
  UpdateBudgetPlanPayload,
} from '../../shared/types'

export const budgetsApi = {
  list(query?: ListBudgetsQuery) {
    return unwrap<BudgetPlanItem[]>(
      financeClient.GET('/finance-budgets', {
        params: { query },
      }),
    )
  },
  getById(id: string) {
    return unwrap<BudgetPlanItem>(
      financeClient.GET('/finance-budgets/{id}', {
        params: { path: { id } },
      }),
    )
  },
  create(body: CreateBudgetPlanPayload) {
    return unwrap<BudgetPlanItem>(
      financeClient.POST('/finance-budgets', {
        body,
      }),
    )
  },
  update(id: string, body: UpdateBudgetPlanPayload) {
    return unwrap<BudgetPlanItem>(
      financeClient.PATCH('/finance-budgets/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },
  approve(id: string) {
    return unwrap<BudgetPlanItem>(
      financeClient.POST('/finance-budgets/{id}/approve', {
        params: { path: { id } },
      }),
    )
  },
  revise(id: string) {
    return unwrap<BudgetPlanItem>(
      financeClient.POST('/finance-budgets/{id}/revise', {
        params: { path: { id } },
      }),
    )
  },
  getRealization(id: string) {
    return unwrap<BudgetRealizationResponse>(
      financeClient.GET('/finance-budgets/{id}/realization', {
        params: { path: { id } },
      }),
    )
  },
  exportRealization(id: string) {
    return unwrapBlob(
      financeClient.GET('/finance-budgets/{id}/realization/export', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    )
  },
}
