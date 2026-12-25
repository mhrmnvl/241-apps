import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  CreateCategoryPayload,
  CreateFundPayload,
  UpdateCategoryPayload,
  UpdateFundPayload,
} from '../../shared/types'

export const fundsApi = {
  listFunds: () => unwrap(financeClient.GET('/finance-funds')),

  createFund: (body: CreateFundPayload) =>
    unwrap(financeClient.POST('/finance-funds', { body })),

  updateFund: (id: string, body: UpdateFundPayload) =>
    unwrap(
      financeClient.PATCH('/finance-funds/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  setFundStatus: (id: string, isActive: boolean) =>
    unwrap(
      financeClient.PATCH('/finance-funds/{id}/status', {
        params: { path: { id } },
        body: { isActive },
      }),
    ),

  removeFund: (id: string) =>
    unwrap(
      financeClient.DELETE('/finance-funds/{id}', {
        params: { path: { id } },
      }),
    ),

  listAllCategories: () =>
    unwrap(financeClient.GET('/finance-funds/categories')),

  listCategories: (fundId: string) =>
    unwrap(
      financeClient.GET('/finance-funds/{fundId}/categories', {
        params: { path: { fundId } },
      }),
    ),

  createCategory: (fundId: string, body: CreateCategoryPayload) =>
    unwrap(
      financeClient.POST('/finance-funds/{fundId}/categories', {
        params: { path: { fundId } },
        body,
      }),
    ),

  updateCategory: (
    fundId: string,
    categoryId: string,
    body: UpdateCategoryPayload,
  ) =>
    unwrap(
      financeClient.PATCH('/finance-funds/{fundId}/categories/{categoryId}', {
        params: { path: { fundId, categoryId } },
        body,
      }),
    ),

  setCategoryStatus: (fundId: string, categoryId: string, isActive: boolean) =>
    unwrap(
      financeClient.PATCH(
        '/finance-funds/{fundId}/categories/{categoryId}/status',
        {
          params: { path: { fundId, categoryId } },
          body: { isActive },
        },
      ),
    ),
}
