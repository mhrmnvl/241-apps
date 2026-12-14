<script setup lang="ts">
import {
  AppCombobox,
  DatePicker,
  FormattedNumberInput,
} from '@mts241alikhlash/ui'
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
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  CashAccountItem,
  StudentRefItem,
  StudentSavingsAccountItem,
  WithdrawSavingsPayload,
} from '../../shared/types'
import { useWithdrawDialogForm } from '../composables/useWithdrawDialogForm'
import WithdrawBalanceBanner from './WithdrawBalanceBanner.vue'

const props = defineProps<{
  open: boolean
  students: StudentRefItem[]
  accountsByUserId: ReadonlyMap<string, StudentSavingsAccountItem>
  cashAccounts: CashAccountItem[]
  canReadSavings: boolean
  fixedUserId?: string
  fixedStudentLabel?: string
  fixedBalance?: number
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: WithdrawSavingsPayload]
}>()

const {
  studentOptions,
  cashAccountOptions,
  studentBalanceQuery,
  currentBalance,
  balanceUnavailable,
  values,
  handleStudentChange,
  onSubmit,
} = useWithdrawDialogForm(props, (payload) => emit('submit', payload))
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="savings-withdraw-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Tarik Tabungan Santri</DialogTitle>
        <DialogDescription>
          Catat penarikan tabungan santri sesuai saldo tabungan yang tersedia.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-3">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <div
            v-if="fixedUserId"
            class="rounded-md border bg-muted/30 px-3 py-2 text-control"
          >
            <p class="text-muted-foreground">Santri</p>
            <p class="font-medium text-foreground">
              {{ fixedStudentLabel || fixedUserId }}
            </p>
          </div>

          <FloatingField
            v-else
            v-slot="{ value }"
            name="userId"
            label="Santri"
            required
            always-float
          >
            <FormControl>
              <AppCombobox
                :model-value="typeof value === 'string' ? value : ''"
                :options="studentOptions"
                :disabled="submitting"
                placeholder="Cari nama atau NIS santri"
                data-testid="withdraw-student-select"
                @update:model-value="handleStudentChange"
              />
            </FormControl>
          </FloatingField>

          <WithdrawBalanceBanner
            v-if="values.userId && !balanceUnavailable"
            :current-balance="currentBalance"
            :is-error="studentBalanceQuery.isError.value"
            :is-pending="studentBalanceQuery.isPending.value"
            @retry="() => void studentBalanceQuery.refetch()"
          />

          <FloatingField
            v-slot="{ value, handleChange }"
            name="transactionDate"
            label="Tanggal Transaksi"
            required
            always-float
          >
            <FormControl>
              <DatePicker
                :model-value="typeof value === 'string' ? value : ''"
                allow-future-dates
                :disabled="submitting"
                data-testid="withdraw-date-input"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="cashAccountId"
            label="Akun Kas / Bank"
            required
            always-float
          >
            <FormControl>
              <AppCombobox
                :model-value="typeof value === 'string' ? value : ''"
                :options="cashAccountOptions"
                :disabled="submitting"
                placeholder="Pilih akun kas"
                data-testid="withdraw-cash-account-select"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="amount"
            label="Nominal Penarikan"
            required
            always-float
          >
            <FormControl>
              <FormattedNumberInput
                :model-value="value"
                prefix="Rp "
                thousands
                numeric
                :disabled="submitting"
                data-testid="withdraw-amount-input"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="note"
            label="Catatan (Opsional)"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                name="note"
                rows="2"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>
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
            type="submit"
            :disabled="submitting"
            data-testid="submit-withdraw-button"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan Penarikan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
