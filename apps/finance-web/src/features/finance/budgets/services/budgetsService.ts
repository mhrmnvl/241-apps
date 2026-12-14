import type {
  CreateBudgetPlanPayload,
  ListBudgetsQuery,
  UpdateBudgetPlanPayload,
} from '../../shared/types'
import { budgetsApi } from '../api/budgetsApi'

export const budgetsService = {
  list(query?: ListBudgetsQuery) {
    return budgetsApi.list(query)
  },
  getById(id: string) {
    return budgetsApi.getById(id)
  },
  create(body: CreateBudgetPlanPayload) {
    return budgetsApi.create(body)
  },
  update(id: string, body: UpdateBudgetPlanPayload) {
    return budgetsApi.update(id, body)
  },
  approve(id: string) {
    return budgetsApi.approve(id)
  },
  revise(id: string) {
    return budgetsApi.revise(id)
  },
  getRealization(id: string) {
    return budgetsApi.getRealization(id)
  },
  exportRealization(id: string) {
    return budgetsApi.exportRealization(id)
  },
}
