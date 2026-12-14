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

export const BILL_RECAP_PAGE_LIMIT = 100
export const MAX_BILL_RECAP_PAGES = 10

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
    const collected: StudentBillItem[] = []
    let total = 0

    for (let page = 1; page <= MAX_BILL_RECAP_PAGES; page += 1) {
      const response = await billsApi.list({
        ...filters,
        page,
        limit: BILL_RECAP_PAGE_LIMIT,
      })
      total = response.meta.total
      collected.push(...response.data)
      if (
        response.data.length < BILL_RECAP_PAGE_LIMIT ||
        collected.length >= total
      ) {
        break
      }
    }

    return {
      data: collected,
      total,
      truncated: total > collected.length,
    }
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
