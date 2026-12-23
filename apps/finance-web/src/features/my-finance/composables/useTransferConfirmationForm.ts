import {
  formatRupiah,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, reactive, ref, watch, type ComputedRef } from 'vue'
import { validateProofFileSelection } from '@/features/finance/shared/schemas/proofSchema'
import type {
  MeBankAccountItem,
  StudentBillItem,
} from '@/features/finance/shared/types'
import type { CreateMeTransferConfirmationPayload } from '../api/myFinanceApi'

export interface PayableTransferLine {
  billId: string
  billNumber: string
  billItemId: string
  description: string
  remainingAmount: number
}

export function useTransferConfirmationForm(params: {
  open: ComputedRef<boolean>
  bankAccounts: ComputedRef<readonly MeBankAccountItem[]>
  bills: ComputedRef<readonly StudentBillItem[]>
  onSubmit: (payload: CreateMeTransferConfirmationPayload) => void
}) {
  const targetCashAccountId = ref('')
  const transferDate = ref(todayWib())
  const note = ref('')
  const proofFile = ref<File | null>(null)
  const formError = ref<string | null>(null)

  const selectedMap = reactive<Record<string, boolean>>({})
  const amountMap = reactive<Record<string, number>>({})

  const payableLines = computed<PayableTransferLine[]>(() => {
    const lines: PayableTransferLine[] = []
    for (const bill of params.bills.value) {
      if (bill.status === 'VOIDED' || bill.remainingAmount <= 0) continue
      for (const item of bill.items) {
        if (item.isVoided || item.remainingAmount <= 0) continue
        lines.push({
          billId: bill.id,
          billNumber: bill.billNumber,
          billItemId: item.id,
          description: item.description,
          remainingAmount: item.remainingAmount,
        })
      }
    }
    return lines
  })

  watch(params.open, (isOpen) => {
    if (!isOpen) return
    const defaultAccount =
      params.bankAccounts.value.find((acc) => acc.isDefault) ??
      params.bankAccounts.value[0]
    targetCashAccountId.value = defaultAccount?.id ?? ''
    transferDate.value = todayWib()
    note.value = ''
    proofFile.value = null
    formError.value = null
    for (const key of Object.keys(selectedMap)) delete selectedMap[key]
    for (const key of Object.keys(amountMap)) delete amountMap[key]
    for (const line of payableLines.value) {
      selectedMap[line.billItemId] = false
      amountMap[line.billItemId] = line.remainingAmount
    }
  })

  watch(
    payableLines,
    (lines) => {
      if (!params.open.value) return
      for (const line of lines) {
        if (!(line.billItemId in selectedMap)) {
          selectedMap[line.billItemId] = false
        }
        if (!(line.billItemId in amountMap)) {
          amountMap[line.billItemId] = line.remainingAmount
        }
      }
    },
    { immediate: true },
  )

  const totalTransfer = computed(() =>
    payableLines.value.reduce((acc, line) => {
      if (!selectedMap[line.billItemId]) return acc
      return acc + (Number(amountMap[line.billItemId]) || 0)
    }, 0),
  )

  function handleProofChange(event: Event) {
    const input = event.target as HTMLInputElement
    const selected = input.files?.[0]
    input.value = ''
    if (!selected) return
    const validationError = validateProofFileSelection(selected)
    if (validationError) {
      formError.value = validationError
      proofFile.value = null
      return
    }
    formError.value = null
    proofFile.value = selected
  }

  function clearProof() {
    proofFile.value = null
  }

  function handleSubmit() {
    formError.value = null
    if (!targetCashAccountId.value) {
      formError.value = 'Pilih rekening bank tujuan terlebih dahulu.'
      return
    }
    if (!transferDate.value) {
      formError.value = 'Tanggal transfer wajib diisi.'
      return
    }
    const items: { billId: string; billItemId: string; amount: number }[] = []
    for (const line of payableLines.value) {
      if (!selectedMap[line.billItemId]) continue
      const amount = Number(amountMap[line.billItemId]) || 0
      if (!Number.isInteger(amount) || amount <= 0) {
        formError.value = `Nominal untuk ${line.description} harus berupa bilangan bulat lebih dari Rp 0.`
        return
      }
      if (amount > line.remainingAmount) {
        formError.value = `Nominal untuk ${line.description} melebihi sisa tagihan (${formatRupiah(line.remainingAmount)}).`
        return
      }
      items.push({
        billId: line.billId,
        billItemId: line.billItemId,
        amount,
      })
    }
    if (items.length === 0) {
      formError.value = 'Pilih minimal satu komponen tagihan yang dibayarkan.'
      return
    }
    if (!proofFile.value) {
      formError.value =
        'Unggah bukti transfer (PDF, JPG, atau PNG) terlebih dahulu.'
      return
    }
    params.onSubmit({
      targetCashAccountId: targetCashAccountId.value,
      transferDate: transferDate.value,
      items,
      note: note.value.trim() || null,
      file: proofFile.value,
    })
  }

  return {
    targetCashAccountId,
    transferDate,
    note,
    proofFile,
    formError,
    selectedMap,
    amountMap,
    payableLines,
    totalTransfer,
    handleProofChange,
    clearProof,
    handleSubmit,
  }
}
