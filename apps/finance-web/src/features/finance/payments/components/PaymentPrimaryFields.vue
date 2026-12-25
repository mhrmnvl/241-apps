<script setup lang="ts">
import {
  AppCombobox,
  DatePicker,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { PAYER_KINDS, PAYMENT_METHOD_LABELS } from '../../shared/config'
import type { StudentBillItem } from '../../shared/types'

defineProps<{
  payerKind: StudentBillItem['payerKind']
  payerOptions: ComboboxOption[]
  cashAccountOptions: ComboboxOption[]
  disabled?: boolean
}>()

const emit = defineEmits<{
  payerKindChange: [value: AcceptableValue]
  payerChange: [value: string | null | undefined]
  paymentMethodChange: [value: AcceptableValue]
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value }"
      name="payerKind"
      label="Jenis Pembayar"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        :disabled="disabled"
        data-testid="payment-payer-kind-select"
        @update:model-value="emit('payerKindChange', $event)"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem :value="PAYER_KINDS.STUDENT">Siswa Aktif</SelectItem>
          <SelectItem :value="PAYER_KINDS.APPLICANT">Pendaftar PPDB</SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value }"
      name="payerUserId"
      :label="
        payerKind === PAYER_KINDS.APPLICANT ? 'Pendaftar PPDB' : 'Siswa Aktif'
      "
      required
      always-float
    >
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="payerOptions"
          :disabled="disabled"
          placeholder="Cari nama atau kode"
          data-testid="payment-payer-select"
          @update:model-value="emit('payerChange', $event)"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="paymentDate"
      label="Tanggal Pembayaran"
      required
      always-float
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          allow-future-dates
          :disabled="disabled"
          data-testid="payment-date-input"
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
          :disabled="disabled"
          placeholder="Pilih akun kas"
          data-testid="payment-cash-account-select"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value }"
      name="paymentMethod"
      label="Metode Pembayaran"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        :disabled="disabled"
        data-testid="payment-method-select"
        @update:model-value="emit('paymentMethodChange', $event)"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="(label, key) in PAYMENT_METHOD_LABELS"
            :key="key"
            :value="key"
          >
            {{ label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>
  </div>
</template>
