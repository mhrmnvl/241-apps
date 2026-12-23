import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { toDateInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, reactive, ref, type Ref } from 'vue'
import type {
  CashierDepositItem,
  CashierDepositSourceItemPayload,
  CashierDepositSourceType,
  UnremittedCashReceiptItem,
  UpdateCashierDepositPayload,
} from '../../shared/types'
import { receiptDescription } from '../utils/receiptDescription'
import { receiptKey } from './useUnremittedSelection'

export interface EditDepositCandidate {
  key: string
  sourceType: CashierDepositSourceType
  sourceId: string
  documentNumber: string
  label: string
  amount: number
  isVoided: boolean
}

export function useDepositWorkflow(options: {
  unremitted: Ref<UnremittedCashReceiptItem[]>
  updateDeposit: (payload: {
    id: string
    body: UpdateCashierDepositPayload
  }) => Promise<CashierDepositItem>
  submitDeposit: (id: string) => Promise<CashierDepositItem>
  receiveDeposit: (id: string) => Promise<CashierDepositItem>
  rejectDeposit: (payload: {
    id: string
    rejectionReason: string
  }) => Promise<CashierDepositItem>
}) {
  const printDepositId = ref<string | null>(null)
  const printOpen = ref(false)
  function openPrintSlip(deposit: CashierDepositItem) {
    printDepositId.value = deposit.id
    printOpen.value = true
  }

  const editTarget = ref<CashierDepositItem | null>(null)
  const editDate = ref(todayWib())
  const editNote = ref('')
  const editSelectedKeys = reactive<Record<string, boolean>>({})
  const editError = ref<string | null>(null)

  const editCandidates = computed<EditDepositCandidate[]>(() => {
    if (!editTarget.value) return []
    const byKey = new Map<string, EditDepositCandidate>()
    for (const item of editTarget.value.items) {
      const key = receiptKey(item)
      byKey.set(key, {
        key,
        sourceType: item.sourceType,
        sourceId: item.sourceId,
        documentNumber: item.documentNumber,
        label: item.counterpartyName || receiptDescription(item),
        amount: item.amount,
        isVoided: item.sourceStatus === 'VOIDED',
      })
    }
    for (const receipt of options.unremitted.value) {
      const key = receiptKey(receipt)
      if (byKey.has(key)) continue
      byKey.set(key, {
        key,
        sourceType: receipt.sourceType,
        sourceId: receipt.sourceId,
        documentNumber: receipt.documentNumber,
        label: receipt.counterpartyName || receiptDescription(receipt),
        amount: receipt.amount,
        isVoided: false,
      })
    }
    return [...byKey.values()]
  })

  function openEditDraft(deposit: CashierDepositItem) {
    editTarget.value = deposit
    editDate.value = toDateInput(deposit.depositDate) || todayWib()
    editNote.value = deposit.note ?? ''
    editError.value = null
    for (const key of Object.keys(editSelectedKeys))
      delete editSelectedKeys[key]
    for (const item of deposit.items) {
      editSelectedKeys[receiptKey(item)] = item.sourceStatus !== 'VOIDED'
    }
  }

  function toggleEditCandidate(key: string, checked: boolean) {
    editSelectedKeys[key] = checked
  }

  async function handleSaveEditDraft() {
    if (!editTarget.value) return
    editError.value = null
    const items: CashierDepositSourceItemPayload[] = editCandidates.value
      .filter((candidate) => editSelectedKeys[candidate.key])
      .map((candidate) => ({
        sourceType: candidate.sourceType,
        sourceId: candidate.sourceId,
      }))
    if (items.length === 0) {
      editError.value = 'Minimal satu penerimaan kas tunai harus tetap dipilih.'
      return
    }
    try {
      await options.updateDeposit({
        id: editTarget.value.id,
        body: {
          depositDate: editDate.value || todayWib(),
          items,
          note: editNote.value.trim() || null,
        },
      })
      editTarget.value = null
    } catch (error: unknown) {
      editError.value = readServiceError(
        error,
        'Gagal memperbarui konsep setoran.',
      )
    }
  }

  const actionError = ref<string | null>(null)

  async function handleSubmitDeposit(deposit: CashierDepositItem) {
    actionError.value = null
    try {
      await options.submitDeposit(deposit.id)
    } catch (error: unknown) {
      actionError.value = readServiceError(
        error,
        'Gagal mengajukan setoran ke bendahara.',
      )
    }
  }

  async function handleReceiveDeposit(deposit: CashierDepositItem) {
    actionError.value = null
    try {
      await options.receiveDeposit(deposit.id)
    } catch (error: unknown) {
      actionError.value = readServiceError(
        error,
        'Gagal mengonfirmasi penerimaan setoran.',
      )
    }
  }

  const rejectTarget = ref<CashierDepositItem | null>(null)
  const rejectionReason = ref('')
  const rejectError = ref<string | null>(null)

  function openRejectDialog(deposit: CashierDepositItem) {
    rejectTarget.value = deposit
    rejectionReason.value = ''
    rejectError.value = null
  }

  async function handleConfirmReject() {
    if (!rejectTarget.value) return
    const trimmed = rejectionReason.value.trim()
    if (!trimmed) {
      rejectError.value = 'Alasan penolakan setoran wajib diisi.'
      return
    }
    rejectError.value = null
    try {
      await options.rejectDeposit({
        id: rejectTarget.value.id,
        rejectionReason: trimmed,
      })
      rejectTarget.value = null
    } catch (error: unknown) {
      rejectError.value = readServiceError(error, 'Gagal menolak setoran.')
    }
  }

  return {
    printDepositId,
    printOpen,
    openPrintSlip,
    editTarget,
    editDate,
    editNote,
    editSelectedKeys,
    editError,
    editCandidates,
    openEditDraft,
    toggleEditCandidate,
    handleSaveEditDraft,
    actionError,
    handleSubmitDeposit,
    handleReceiveDeposit,
    rejectTarget,
    rejectionReason,
    rejectError,
    openRejectDialog,
    handleConfirmReject,
  }
}
