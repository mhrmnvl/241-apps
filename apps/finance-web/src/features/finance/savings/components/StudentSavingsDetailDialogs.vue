<script setup lang="ts">
import VoidReasonDialog from '../../shared/components/VoidReasonDialog.vue'
import type {
  CashAccountItem,
  DepositSavingsPayload,
  StudentSavingsAccountItem,
  StudentSavingsTransactionItem,
  StudentSavingsTransactionsMeta,
  WithdrawSavingsPayload,
} from '../../shared/types'
import DepositDialog from './DepositDialog.vue'
import SavingsSlipPrintDialog from './SavingsSlipPrintDialog.vue'
import WithdrawDialog from './WithdrawDialog.vue'

defineProps<{
  accountMeta: StudentSavingsTransactionsMeta
  userId: string
  fixedStudentLabel: string
  cashAccounts: CashAccountItem[]
  cashAccountsById: ReadonlyMap<string, CashAccountItem>
  canRead: boolean
  slipTarget: StudentSavingsTransactionItem | null
  depositSubmitting: boolean
  depositError: string | null
  withdrawSubmitting: boolean
  withdrawError: string | null
  voidTarget: StudentSavingsTransactionItem | null
  voidSubmitting: boolean
  voidError: string | null
}>()

const emit = defineEmits<{
  deposit: [payload: DepositSavingsPayload]
  withdraw: [payload: WithdrawSavingsPayload]
  voidSubmit: [payload: { voidReason: string; reversalDate?: string }]
  closeVoid: []
}>()

const slipOpen = defineModel<boolean>('slipOpen', { required: true })
const depositOpen = defineModel<boolean>('depositOpen', { required: true })
const withdrawOpen = defineModel<boolean>('withdrawOpen', { required: true })

const emptyAccountsMap = new Map<string, StudentSavingsAccountItem>()
</script>

<template>
  <SavingsSlipPrintDialog
    v-model:open="slipOpen"
    :transaction="slipTarget"
    :student-name="accountMeta.studentName ?? null"
    :student-nis="accountMeta.studentNis ?? null"
    :cash-account-name="
      slipTarget
        ? (cashAccountsById.get(slipTarget.cashAccountId)?.name ?? null)
        : null
    "
  />

  <DepositDialog
    v-model:open="depositOpen"
    :students="[]"
    :cash-accounts="cashAccounts"
    :fixed-user-id="userId"
    :fixed-student-label="fixedStudentLabel"
    :submitting="depositSubmitting"
    :error-message="depositError"
    @submit="emit('deposit', $event)"
  />

  <WithdrawDialog
    v-model:open="withdrawOpen"
    :students="[]"
    :accounts-by-user-id="emptyAccountsMap"
    :cash-accounts="cashAccounts"
    :can-read-savings="canRead"
    :fixed-user-id="userId"
    :fixed-student-label="fixedStudentLabel"
    :fixed-balance="accountMeta.currentBalance"
    :submitting="withdrawSubmitting"
    :error-message="withdrawError"
    @submit="emit('withdraw', $event)"
  />

  <VoidReasonDialog
    :open="voidTarget !== null"
    title="Batalkan Mutasi Tabungan"
    confirm-label="Batalkan Mutasi"
    :document-number="voidTarget?.slipNumber"
    :submitting="voidSubmitting"
    :error-message="voidError"
    @update:open="(val) => val || emit('closeVoid')"
    @submit="emit('voidSubmit', $event)"
  />
</template>
