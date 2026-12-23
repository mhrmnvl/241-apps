import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  CASH_TRANSACTION_STATUS_LABELS,
  CATEGORY_DIRECTION_LABELS,
} from '../../shared/config'
import type {
  CashAccountItem,
  CashTransactionItem,
  FundItem,
} from '../../shared/types'

export function useTransactionsDialogs(options: {
  transactions: Ref<CashTransactionItem[]>
  cashAccountsById: Ref<ReadonlyMap<string, CashAccountItem>>
  fundsById: Ref<ReadonlyMap<string, FundItem>>
  submit: (id: string) => Promise<CashTransactionItem>
  voidTx: (payload: {
    id: string
    voidReason: string
    reversalDate?: string
  }) => Promise<CashTransactionItem>
}) {
  const router = useRouter()
  const detailOpen = ref(false)
  const detailTxId = ref<string | null>(null)
  const detailTx = computed(
    () =>
      options.transactions.value.find((item) => item.id === detailTxId.value) ??
      null,
  )
  const voidTarget = ref<CashTransactionItem | null>(null)
  const voidError = ref<string | null>(null)
  const filterOpen = ref(false)

  function openCreate() {
    void router.push({ name: 'finance-transaction-create' })
  }

  function openEdit(tx: CashTransactionItem) {
    void router.push({
      name: 'finance-transaction-edit',
      params: { id: tx.id },
    })
  }

  function openDetail(tx: CashTransactionItem) {
    detailTxId.value = tx.id
    detailOpen.value = true
  }

  function openVoid(tx: CashTransactionItem) {
    voidError.value = null
    voidTarget.value = tx
  }

  function handleExportCsv() {
    downloadCsv(
      'transaksi-kas.csv',
      [
        'No. Dokumen',
        'Tanggal',
        'Arah',
        'Pos Dana',
        'Akun Kas',
        'Uraian',
        'Nominal',
        'Status',
      ],
      options.transactions.value.map((tx) => [
        tx.documentNumber,
        formatDate(tx.transactionDate),
        CATEGORY_DIRECTION_LABELS[tx.direction],
        options.fundsById.value.get(tx.fundId)?.name ?? tx.fundId,
        options.cashAccountsById.value.get(tx.cashAccountId)?.name ??
          tx.cashAccountId,
        tx.description,
        tx.amount,
        CASH_TRANSACTION_STATUS_LABELS[tx.status],
      ]),
    )
  }

  async function handleSubmitRow(tx: CashTransactionItem) {
    try {
      await options.submit(tx.id)
      detailOpen.value = false
    } catch {
      return
    }
  }

  async function handleVoid(payload: {
    voidReason: string
    reversalDate?: string
  }) {
    if (!voidTarget.value) return
    voidError.value = null
    try {
      await options.voidTx({
        id: voidTarget.value.id,
        voidReason: payload.voidReason,
        reversalDate: payload.reversalDate,
      })
      voidTarget.value = null
      detailOpen.value = false
    } catch (error: unknown) {
      voidError.value = readServiceError(
        error,
        'Gagal membatalkan transaksi kas.',
      )
    }
  }

  return {
    detailOpen,
    detailTx,
    voidTarget,
    voidError,
    filterOpen,
    openCreate,
    openEdit,
    openDetail,
    openVoid,
    handleExportCsv,
    handleSubmitRow,
    handleVoid,
  }
}
