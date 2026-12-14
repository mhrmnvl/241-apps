<script setup lang="ts">
import { useId } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AccountItem, CashAccountItem } from '../../shared/types'

defineProps<{
  activeCashAccounts: CashAccountItem[]
  recoveryAccounts: AccountItem[]
  isNegativeDelta: boolean
  submitting: boolean
}>()

const cashAccountId = defineModel<string>('cashAccountId', { required: true })
const transactionDate = defineModel<string>('transactionDate', {
  required: true,
})
const recoveryAccountCode = defineModel<string>('recoveryAccountCode', {
  required: true,
})

const cashSelectId = useId()
const dateInputId = useId()
const recoverySelectId = useId()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingLabelField
      label="Akun Kas"
      :for="cashSelectId"
      required
      floating
    >
      <Select
        v-model="cashAccountId"
        :disabled="submitting"
        data-testid="payroll-cash-account-select"
      >
        <SelectTrigger
          :id="cashSelectId"
          class="w-full"
        >
          <SelectValue placeholder="Pilih akun kas..." />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="item in activeCashAccounts"
            :key="item.id"
            :value="item.id"
          >
            {{ item.code }} - {{ item.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Tanggal Posting"
      :for="dateInputId"
      required
      floating
    >
      <DatePicker
        :id="dateInputId"
        v-model="transactionDate"
        :disabled="submitting"
        data-testid="payroll-date-input"
      />
    </FloatingLabelField>
  </div>

  <div
    v-if="isNegativeDelta"
    class="space-y-2 rounded-md border bg-muted/30 p-3"
  >
    <FloatingLabelField
      label="Akun Pemulihan Selisih Turun"
      :for="recoverySelectId"
      required
      floating
    >
      <Select
        v-model="recoveryAccountCode"
        :disabled="submitting"
        data-testid="payroll-recovery-account-select"
      >
        <SelectTrigger
          :id="recoverySelectId"
          class="w-full"
        >
          <SelectValue placeholder="Pilih akun pemulihan..." />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="acc in recoveryAccounts"
            :key="acc.id"
            :value="acc.code"
          >
            {{ acc.code }} - {{ acc.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>
    <p class="text-xs text-muted-foreground">
      Koreksi turun gaji mendebit kas yang dikembalikan dan mengkredit akun
      beban (mis. 5101) atau pendapatan lain-lain (4109). Bila kelebihan bayar
      dicatat sebagai piutang pegawai (1209), catat terpisah di menu Jurnal
      &amp; Penyesuaian.
    </p>
  </div>
</template>
