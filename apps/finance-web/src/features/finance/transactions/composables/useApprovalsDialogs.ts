import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { fundsService } from '../../settings/services/fundsService'
import {
  readOverBudget,
  type OverBudgetDetails,
} from '../../shared/overBudget'
import type { CashTransactionItem, FundItem } from '../../shared/types'

export function useApprovalsDialogs(options: {
  selectedId: Ref<string | null>
  fundsById: Ref<ReadonlyMap<string, FundItem>>
  approve: (payload: {
    id: string
    confirmOverBudget?: boolean
  }) => Promise<CashTransactionItem>
  reject: (payload: {
    id: string
    rejectionReason: string
  }) => Promise<CashTransactionItem>
}) {
  const detailOpen = ref(false)
  const rejectTarget = ref<CashTransactionItem | null>(null)
  const rejectError = ref<string | null>(null)
  const overBudgetState = ref<{
    tx: CashTransactionItem
    details: OverBudgetDetails
  } | null>(null)
  const filterOpen = ref(false)

  const overBudgetCategoriesQuery = useQuery({
    queryKey: computed(() => [
      'finance',
      'categories',
      overBudgetState.value?.tx.fundId ?? '',
    ]),
    queryFn: () =>
      fundsService.listCategories(overBudgetState.value?.tx.fundId ?? ''),
    enabled: computed(() => Boolean(overBudgetState.value?.tx.fundId)),
  })

  const overBudgetFundName = computed(() => {
    const fundId = overBudgetState.value?.tx.fundId
    return fundId ? (options.fundsById.value.get(fundId)?.name ?? null) : null
  })

  const overBudgetCategoryName = computed(() => {
    const categoryId = overBudgetState.value?.tx.categoryId
    if (!categoryId) return null
    return (
      overBudgetCategoriesQuery.data.value?.find((cat) => cat.id === categoryId)
        ?.name ?? null
    )
  })

  function openDetail(tx: CashTransactionItem) {
    options.selectedId.value = tx.id
    detailOpen.value = true
  }

  async function approveItem(
    tx: CashTransactionItem,
    confirmOverBudget = false,
  ) {
    try {
      await options.approve({ id: tx.id, confirmOverBudget })
      overBudgetState.value = null
      detailOpen.value = false
    } catch (error: unknown) {
      const details = readOverBudget(error)
      overBudgetState.value = details && { tx, details }
    }
  }

  function openReject(tx: CashTransactionItem) {
    rejectError.value = null
    rejectTarget.value = tx
  }

  async function handleReject(rejectionReason: string) {
    if (!rejectTarget.value) return
    rejectError.value = null
    try {
      await options.reject({
        id: rejectTarget.value.id,
        rejectionReason,
      })
      rejectTarget.value = null
      detailOpen.value = false
    } catch (error: unknown) {
      rejectError.value = readServiceError(
        error,
        'Gagal menolak pengajuan pengeluaran.',
      )
    }
  }

  return {
    detailOpen,
    rejectTarget,
    rejectError,
    overBudgetState,
    filterOpen,
    overBudgetFundName,
    overBudgetCategoryName,
    openDetail,
    approveItem,
    openReject,
    handleReject,
  }
}
