import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  AdjustBillPayload,
  BulkSppPayload,
  BulkSppResult,
  IssueBillPayload,
  ListBillsQuery,
  PaginatedResult,
  StudentBillItem,
  VoidBillPayload,
} from '../../shared/types'
import { billsApi } from '../api/billsApi'

export interface BillRecapListResult {
  data: StudentBillItem[]
  total: number
  truncated: boolean
}

export const billsService = {
  list: (query?: ListBillsQuery): Promise<PaginatedResult<StudentBillItem>> =>
    billsApi.list(query),

  async listAllForRecap(
    filters?: Omit<ListBillsQuery, 'page' | 'limit'>,
  ): Promise<BillRecapListResult> {
    let total = 0
    const data = await fetchAllPages(async (page, limit) => {
      const response = await billsApi.list({ ...filters, page, limit })
      total = response.meta.total
      return response
    })
    return { data, total, truncated: total > data.length }
  },

  getById: (id: string): Promise<StudentBillItem> => billsApi.getById(id),

  issue: (payload: IssueBillPayload): Promise<StudentBillItem> =>
    billsApi.issue(payload),

  bulkSpp: (payload: BulkSppPayload): Promise<BulkSppResult> =>
    billsApi.bulkSpp(payload),

  adjust: (id: string, payload: AdjustBillPayload): Promise<StudentBillItem> =>
    billsApi.adjust(id, payload),

  void: (id: string, payload: VoidBillPayload): Promise<StudentBillItem> =>
    billsApi.void(id, payload),
}
