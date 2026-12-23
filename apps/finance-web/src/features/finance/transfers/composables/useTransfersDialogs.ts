import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import type {
  CashTransferItem,
  CreateCashTransferPayload,
  CreateFundTransferPayload,
  FundTransferItem,
} from '../../shared/types'

export function useTransfersDialogs(actions: {
  createCashTransfer: (
    payload: CreateCashTransferPayload,
  ) => Promise<CashTransferItem>
  voidCashTransfer: (payload: {
    id: string
    voidReason: string
    reversalDate?: string
  }) => Promise<CashTransferItem>
  createFundTransfer: (
    payload: CreateFundTransferPayload,
  ) => Promise<FundTransferItem>
  voidFundTransfer: (payload: {
    id: string
    voidReason: string
    reversalDate?: string
  }) => Promise<FundTransferItem>
}) {
  const cashDialogOpen = ref(false)
  const cashFormError = ref<string | null>(null)
  const fundDialogOpen = ref(false)
  const fundFormError = ref<string | null>(null)
  const voidTarget = ref<{
    kind: 'cash' | 'fund'
    id: string
    documentNumber: string
  } | null>(null)
  const voidError = ref<string | null>(null)

  function openCashDialog() {
    cashFormError.value = null
    cashDialogOpen.value = true
  }

  function openFundDialog() {
    fundFormError.value = null
    fundDialogOpen.value = true
  }

  function openVoid(kind: 'cash' | 'fund', id: string, documentNumber: string) {
    voidError.value = null
    voidTarget.value = { kind, id, documentNumber }
  }

  async function handleCreateCashTransfer(payload: CreateCashTransferPayload) {
    cashFormError.value = null
    try {
      await actions.createCashTransfer(payload)
      cashDialogOpen.value = false
    } catch (error: unknown) {
      cashFormError.value = readServiceError(
        error,
        'Gagal menyimpan pindah kas.',
      )
    }
  }

  async function handleCreateFundTransfer(payload: CreateFundTransferPayload) {
    fundFormError.value = null
    try {
      await actions.createFundTransfer(payload)
      fundDialogOpen.value = false
    } catch (error: unknown) {
      fundFormError.value = readServiceError(
        error,
        'Gagal menyimpan pindah pos.',
      )
    }
  }

  async function handleVoid(payload: {
    voidReason: string
    reversalDate?: string
  }) {
    if (!voidTarget.value) return
    voidError.value = null
    try {
      const req = {
        id: voidTarget.value.id,
        voidReason: payload.voidReason,
        reversalDate: payload.reversalDate,
      }
      if (voidTarget.value.kind === 'cash') {
        await actions.voidCashTransfer(req)
      } else {
        await actions.voidFundTransfer(req)
      }
      voidTarget.value = null
    } catch (error: unknown) {
      voidError.value = readServiceError(
        error,
        'Gagal membatalkan transfer.',
      )
    }
  }

  return {
    cashDialogOpen,
    cashFormError,
    fundDialogOpen,
    fundFormError,
    voidTarget,
    voidError,
    openCashDialog,
    openFundDialog,
    openVoid,
    handleCreateCashTransfer,
    handleCreateFundTransfer,
    handleVoid,
  }
}
