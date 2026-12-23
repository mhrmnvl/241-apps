<script setup lang="ts">
import {
  formatMonthYear,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type {
  AccountItem,
  CashAccountItem,
  FundItem,
  PayrollRunIntegrationItem,
  PostPayrollRunPayload,
} from '../../shared/types'
import { usePayrollPostForm } from '../composables/usePayrollPostForm'
import PayrollAllocationsSection from './PayrollAllocationsSection.vue'
import PayrollPostHeaderFields from './PayrollPostHeaderFields.vue'

const props = defineProps<{
  open: boolean
  run: PayrollRunIntegrationItem | null
  cashAccounts: CashAccountItem[]
  accounts: AccountItem[]
  funds: FundItem[]
  submitting: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: PostPayrollRunPayload]
}>()

const {
  cashAccountId,
  transactionDate,
  recoveryAccountCode,
  allocations,
  validationError,
  activeCashAccounts,
  operationalFunds,
  recoveryAccounts,
  isNegativeDelta,
  targetAbsDelta,
  allocationTotal,
  difference,
  canSubmit,
  addAllocationRow,
  removeAllocationRow,
  updateRowFund,
  updateRowAmount,
  handleSubmit,
} = usePayrollPostForm({
  open: computed(() => props.open),
  run: computed(() => props.run),
  cashAccounts: computed(() => props.cashAccounts),
  accounts: computed(() => props.accounts),
  funds: computed(() => props.funds),
  submitting: computed(() => props.submitting),
  onSubmit: (payload) => emit('submit', payload),
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(val) => emit('update:open', val)"
  >
    <DialogContent
      size="xl"
      data-testid="payroll-post-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{
            isNegativeDelta
              ? 'Posting Koreksi Turun Gaji'
              : 'Posting Pengeluaran Daftar Gaji'
          }}
        </DialogTitle>
        <DialogDescription v-if="run">
          Periode {{ formatMonthYear(run.year, run.month) }} (#{{
            run.sequence
          }}) dengan selisih bersih {{ formatRupiah(run.deltaNet) }}.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="handleSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage || validationError"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>
              {{ errorMessage ?? validationError }}
            </AlertDescription>
          </Alert>

          <PayrollPostHeaderFields
            v-model:cash-account-id="cashAccountId"
            v-model:transaction-date="transactionDate"
            v-model:recovery-account-code="recoveryAccountCode"
            :active-cash-accounts="activeCashAccounts"
            :recovery-accounts="recoveryAccounts"
            :is-negative-delta="isNegativeDelta"
            :submitting="submitting"
          />

          <PayrollAllocationsSection
            :allocations="allocations"
            :operational-funds="operationalFunds"
            :target-abs-delta="targetAbsDelta"
            :allocation-total="allocationTotal"
            :difference="difference"
            :submitting="submitting"
            @add-row="addAllocationRow"
            @remove-row="removeAllocationRow"
            @update-fund="updateRowFund"
            @update-amount="updateRowAmount"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="button"
            :disabled="!canSubmit"
            data-testid="submit-post-payroll"
            @click="handleSubmit"
          >
            {{ submitting ? 'Memposting...' : 'Posting ke Jurnal' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
