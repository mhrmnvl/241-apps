<script setup lang="ts">
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import type {
  CashAccountItem,
  DepositSavingsPayload,
  StudentRefItem,
  StudentSavingsAccountItem,
  WithdrawSavingsPayload,
} from '../../shared/types'
import DepositDialog from './DepositDialog.vue'
import SavingsAccountFilterFields from './SavingsAccountFilterFields.vue'
import WithdrawDialog from './WithdrawDialog.vue'

defineProps<{
  students: StudentRefItem[]
  accountsByUserId: ReadonlyMap<string, StudentSavingsAccountItem>
  cashAccounts: CashAccountItem[]
  canRead: boolean
  depositSubmitting: boolean
  depositError: string | null
  withdrawSubmitting: boolean
  withdrawError: string | null
}>()

const emit = defineEmits<{
  resetFilters: []
  deposit: [payload: DepositSavingsPayload]
  withdraw: [payload: WithdrawSavingsPayload]
}>()

const filterOpen = defineModel<boolean>('filterOpen', { required: true })
const activeStatus = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'activeStatus',
  { required: true },
)
const depositOpen = defineModel<boolean>('depositOpen', { required: true })
const withdrawOpen = defineModel<boolean>('withdrawOpen', { required: true })
</script>

<template>
  <FinanceFilterDialog
    v-model:open="filterOpen"
    title="Filter Tabungan Santri"
    description="Saring daftar rekening tabungan berdasarkan status aktif rekening."
    @reset="emit('resetFilters')"
  >
    <SavingsAccountFilterFields v-model:active-status="activeStatus" />
  </FinanceFilterDialog>

  <DepositDialog
    v-model:open="depositOpen"
    :students="students"
    :cash-accounts="cashAccounts"
    :submitting="depositSubmitting"
    :error-message="depositError"
    @submit="emit('deposit', $event)"
  />

  <WithdrawDialog
    v-model:open="withdrawOpen"
    :students="students"
    :accounts-by-user-id="accountsByUserId"
    :cash-accounts="cashAccounts"
    :can-read-savings="canRead"
    :submitting="withdrawSubmitting"
    :error-message="withdrawError"
    @submit="emit('withdraw', $event)"
  />
</template>
