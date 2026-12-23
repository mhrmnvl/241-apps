import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, reactive, ref, watch, type Ref } from 'vue'
import type {
  CashierDepositItem,
  CashierDepositSourceItemPayload,
  CreateCashierDepositPayload,
  UnremittedCashReceiptItem,
} from '../../shared/types'

export interface SelectedSourceBreakdown {
  billPayment: number
  savingsDeposit: number
  cashInflow: number
}

export function receiptKey(refItem: CashierDepositSourceItemPayload): string {
  return `${refItem.sourceType}:${refItem.sourceId}`
}

export function useUnremittedSelection(options: {
  unremitted: Ref<UnremittedCashReceiptItem[]>
  activeTab: Ref<'unremitted' | 'deposits'>
  createDeposit: (
    body: CreateCashierDepositPayload,
  ) => Promise<CashierDepositItem>
}) {
  const selectedKeys = reactive<Record<string, boolean>>({})
  const depositDate = ref(todayWib())
  const depositNote = ref('')
  const createError = ref<string | null>(null)

  watch(options.unremitted, (rows) => {
    const validKeys = new Set(rows.map((item) => receiptKey(item)))
    for (const key of Object.keys(selectedKeys)) {
      if (!validKeys.has(key)) delete selectedKeys[key]
    }
  })

  const selectedReceipts = computed(() =>
    options.unremitted.value.filter((item) => selectedKeys[receiptKey(item)]),
  )

  const totalUnremittedAmount = computed(() =>
    options.unremitted.value.reduce((sum, item) => sum + item.amount, 0),
  )

  const selectedTotalAmount = computed(() =>
    selectedReceipts.value.reduce((sum, item) => sum + item.amount, 0),
  )

  const selectedBreakdown = computed<SelectedSourceBreakdown>(() => {
    let billPayment = 0
    let savingsDeposit = 0
    let cashInflow = 0
    for (const item of selectedReceipts.value) {
      if (item.sourceType === 'BILL_PAYMENT') billPayment += item.amount
      else if (item.sourceType === 'SAVINGS_DEPOSIT')
        savingsDeposit += item.amount
      else cashInflow += item.amount
    }
    return { billPayment, savingsDeposit, cashInflow }
  })

  const allSelected = computed(
    () =>
      options.unremitted.value.length > 0 &&
      options.unremitted.value.every((item) =>
        Boolean(selectedKeys[receiptKey(item)]),
      ),
  )

  function toggleSelectAll(checked: boolean) {
    for (const item of options.unremitted.value) {
      selectedKeys[receiptKey(item)] = checked
    }
  }

  function toggleItem(key: string, checked: boolean) {
    selectedKeys[key] = checked
  }

  async function handleCreateDeposit() {
    createError.value = null
    const items: CashierDepositSourceItemPayload[] = selectedReceipts.value.map(
      (item) => ({
        sourceType: item.sourceType,
        sourceId: item.sourceId,
      }),
    )
    if (items.length === 0) {
      createError.value =
        'Pilih minimal satu penerimaan kas tunai untuk disetor.'
      return
    }
    try {
      await options.createDeposit({
        depositDate: depositDate.value || todayWib(),
        items,
        note: depositNote.value.trim() || null,
      })
      for (const item of items) delete selectedKeys[receiptKey(item)]
      depositNote.value = ''
      options.activeTab.value = 'deposits'
    } catch (error: unknown) {
      createError.value = readServiceError(
        error,
        'Gagal membuat konsep setoran kasir.',
      )
    }
  }

  return {
    selectedKeys,
    depositDate,
    depositNote,
    createError,
    selectedReceipts,
    totalUnremittedAmount,
    selectedTotalAmount,
    selectedBreakdown,
    allSelected,
    toggleSelectAll,
    toggleItem,
    handleCreateDeposit,
  }
}
