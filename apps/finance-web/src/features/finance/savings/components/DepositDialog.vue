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
  DepositSavingsPayload,
  StudentRefItem,
} from '../../shared/types'
import { useDepositDialogForm } from '../composables/useDepositDialogForm'
import DepositOpeningBalanceSection from './DepositOpeningBalanceSection.vue'

const props = defineProps<{
  open: boolean
  students: StudentRefItem[]
  cashAccounts: CashAccountItem[]
  fixedUserId?: string
  fixedStudentLabel?: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: DepositSavingsPayload]
}>()

const {
  studentOptions,
  cashAccountOptions,
  values,
  setFieldValue,
  handleStudentChange,
  onSubmit,
} = useDepositDialogForm(props, (payload) => emit('submit', payload))
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="savings-deposit-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Setor Tabungan Santri</DialogTitle>
        <DialogDescription>
          Catat setoran tabungan santri atau saldo awal migrasi tabungan per
          santri.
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
                data-testid="deposit-student-select"
                @update:model-value="handleStudentChange"
              />
            </FormControl>
          </FloatingField>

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
                data-testid="deposit-date-input"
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
                data-testid="deposit-cash-account-select"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="amount"
            label="Nominal Setoran"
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
                data-testid="deposit-amount-input"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>

          <DepositOpeningBalanceSection
            :checked="Boolean(values.isOpeningBalance)"
            :disabled="submitting"
            @update:checked="(val) => setFieldValue('isOpeningBalance', val)"
          />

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
            data-testid="submit-deposit-button"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan Setoran' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
