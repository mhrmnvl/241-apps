import { journalsApi } from '../api/journalsApi'
import { periodsApi } from '../api/periodsApi'
import type {
  FiscalPeriodItem,
  JournalEntryItem,
  PostOpeningBalancePayload,
  ReopenPeriodPayload,
} from '../../shared/types'

export const periodsService = {
  listPeriods: (year?: number): Promise<FiscalPeriodItem[]> =>
    periodsApi.listPeriods(year),

  closePeriod: (year: number, month: number): Promise<FiscalPeriodItem> =>
    periodsApi.closePeriod(year, month),

  reopenPeriod: (
    year: number,
    month: number,
    payload: ReopenPeriodPayload,
  ): Promise<FiscalPeriodItem> => periodsApi.reopenPeriod(year, month, payload),

  postOpeningBalance: (
    payload: PostOpeningBalancePayload,
  ): Promise<JournalEntryItem> => journalsApi.postOpeningBalance(payload),
}
