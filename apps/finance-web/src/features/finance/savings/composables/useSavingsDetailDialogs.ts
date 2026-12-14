import { ref } from 'vue'
import { extractFinanceError } from '../../shared/format'
import type {
  DepositSavingsPayload,
  StudentSavingsTransactionItem,
  VoidSavingsTransactionPayload,
  WithdrawSavingsPayload,
} from '../../shared/types'

export function useSavingsDetailDialogs(options: {
  deposit: (
    payload: DepositSavingsPayload,
  ) => Promise<StudentSavingsTransactionItem>
  withdraw: (
    payload: WithdrawSavingsPayload,
  ) => Promise<StudentSavingsTransactionItem>
  voidTransaction: (payload: {
    id: string
    payload: VoidSavingsTransactionPayload
  }) => Promise<StudentSavingsTransactionItem>
}) {
  const filterOpen = ref(false)
  const depositOpen = ref(false)
  const depositError = ref<string | null>(null)
  const withdrawOpen = ref(false)
  const withdrawError = ref<string | null>(null)
  const slipTarget = ref<StudentSavingsTransactionItem | null>(null)
  const slipOpen = ref(false)
  const voidTarget = ref<StudentSavingsTransactionItem | null>(null)
  const voidError = ref<string | null>(null)

  function openDeposit() {
    depositError.value = null
    depositOpen.value = true
  }

  function openWithdraw() {
    withdrawError.value = null
    withdrawOpen.value = true
  }

  function openSlip(tx: StudentSavingsTransactionItem) {
    slipTarget.value = tx
    slipOpen.value = true
  }

  function openVoid(tx: StudentSavingsTransactionItem) {
    voidError.value = null
    voidTarget.value = tx
  }

  async function handleDeposit(payload: DepositSavingsPayload) {
    depositError.value = null
    try {
      await options.deposit(payload)
      depositOpen.value = false
    } catch (error: unknown) {
      depositError.value = extractFinanceError(
        error,
        'Gagal mencatat setoran tabungan.',
      )
    }
  }

  async function handleWithdraw(payload: WithdrawSavingsPayload) {
    withdrawError.value = null
    try {
      await options.withdraw(payload)
      withdrawOpen.value = false
    } catch (error: unknown) {
      withdrawError.value = extractFinanceError(
        error,
        'Gagal mencatat penarikan tabungan.',
      )
    }
  }

  async function handleVoid(payload: VoidSavingsTransactionPayload) {
    if (!voidTarget.value) return
    voidError.value = null
    try {
      await options.voidTransaction({ id: voidTarget.value.id, payload })
      voidTarget.value = null
    } catch (error: unknown) {
      voidError.value = extractFinanceError(
        error,
        'Gagal membatalkan mutasi tabungan.',
      )
    }
  }

  return {
    filterOpen,
    depositOpen,
    depositError,
    withdrawOpen,
    withdrawError,
    slipTarget,
    slipOpen,
    voidTarget,
    voidError,
    openDeposit,
    openWithdraw,
    openSlip,
    openVoid,
    handleDeposit,
    handleWithdraw,
    handleVoid,
  }
}
