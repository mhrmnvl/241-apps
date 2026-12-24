import { fundsApi } from '../api/fundsApi'
import type {
  CreateCategoryPayload,
  CreateFundPayload,
  FundItem,
  TransactionCategoryItem,
  UpdateCategoryPayload,
  UpdateFundPayload,
} from '../../shared/types'

export const fundsService = {
  listFunds: (): Promise<FundItem[]> => fundsApi.listFunds(),

  createFund: (payload: CreateFundPayload): Promise<FundItem> =>
    fundsApi.createFund(payload),

  updateFund: (id: string, payload: UpdateFundPayload): Promise<FundItem> =>
    fundsApi.updateFund(id, payload),

  setFundStatus: (id: string, isActive: boolean): Promise<FundItem> =>
    fundsApi.setFundStatus(id, isActive),

  removeFund: (id: string): Promise<void> =>
    fundsApi.removeFund(id).then(() => undefined),

  listAllCategories: (): Promise<TransactionCategoryItem[]> =>
    fundsApi.listAllCategories(),

  listCategories: (fundId: string): Promise<TransactionCategoryItem[]> =>
    fundsApi.listCategories(fundId),

  createCategory: (
    fundId: string,
    payload: CreateCategoryPayload,
  ): Promise<TransactionCategoryItem> =>
    fundsApi.createCategory(fundId, payload),

  updateCategory: (
    fundId: string,
    categoryId: string,
    payload: UpdateCategoryPayload,
  ): Promise<TransactionCategoryItem> =>
    fundsApi.updateCategory(fundId, categoryId, payload),

  setCategoryStatus: (
    fundId: string,
    categoryId: string,
    isActive: boolean,
  ): Promise<TransactionCategoryItem> =>
    fundsApi.setCategoryStatus(fundId, categoryId, isActive),
}
