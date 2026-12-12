import { journalsApi } from '../api/journalsApi'
import type {
  JournalEntryItem,
  ListJournalsQuery,
  PaginatedResult,
  PostManualJournalPayload,
  ReverseJournalPayload,
} from '../../shared/types'

export const journalsService = {
  list: (
    query?: ListJournalsQuery,
  ): Promise<PaginatedResult<JournalEntryItem>> => journalsApi.list(query),

  getById: (id: string): Promise<JournalEntryItem> => journalsApi.getById(id),

  postManual: (payload: PostManualJournalPayload): Promise<JournalEntryItem> =>
    journalsApi.postManual(payload),

  reverse: (
    id: string,
    payload: ReverseJournalPayload,
  ): Promise<JournalEntryItem> => journalsApi.reverse(id, payload),
}
