import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import type {
  CashTransferItem,
  DateRangeValue,
  ListTransfersQuery,
} from '../../shared/types'

export type TransferSortState = { id: string; desc: boolean } | null

export function useTransferTabQuery() {
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const sort: Ref<TransferSortState> = ref({ id: 'transferDate', desc: true })
  const status = ref<'ALL' | CashTransferItem['status']>('ALL')
  const cashAccountId = ref('ALL')
  const fundId = ref('ALL')
  const dateRange = ref<DateRangeValue>({ start: '', end: '' })

  watch([status, cashAccountId, fundId, dateRange, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListTransfersQuery>(() => {
    const sortId = sort.value?.id
    const sortBy: ListTransfersQuery['sortBy'] =
      sortId === 'documentNumber' ||
      sortId === 'amount' ||
      sortId === 'createdAt'
        ? sortId
        : 'transferDate'
    const sortOrder: ListTransfersQuery['sortOrder'] =
      sort.value === null ? 'desc' : sort.value.desc ? 'desc' : 'asc'

    return {
      page: page.value,
      limit: pageSize.value,
      sortBy,
      sortOrder,
      ...(status.value !== 'ALL' && { status: status.value }),
      ...(cashAccountId.value !== 'ALL' && {
        cashAccountId: cashAccountId.value,
      }),
      ...(fundId.value !== 'ALL' && { fundId: fundId.value }),
      ...(dateRange.value.start && { dateFrom: dateRange.value.start }),
      ...(dateRange.value.end && { dateTo: dateRange.value.end }),
    }
  })

  return {
    page,
    pageSize,
    sort,
    status,
    cashAccountId,
    fundId,
    dateRange,
    queryParams,
  }
}
