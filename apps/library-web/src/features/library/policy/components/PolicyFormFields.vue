<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Label } from '@mts241alikhlash/ui/label'

defineProps<{
  blockBorrowOnOverdue: boolean
  blockBorrowOnUnpaidFine: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:blockBorrowOnOverdue': [value: boolean]
  'update:blockBorrowOnUnpaidFine': [value: boolean]
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="maxActiveLoans"
      label="Maksimal Pinjaman Aktif"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="buku"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="loanDurationDays"
      label="Durasi Pinjaman"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="hari"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="maxRenewals"
      label="Maksimal Perpanjangan"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="kali"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="renewalDurationDays"
      label="Durasi Perpanjangan"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="hari"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="dailyFineRupiah"
      label="Denda Keterlambatan / Hari"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          thousands
          prefix="Rp"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </div>

  <div class="space-y-2">
    <div class="flex items-center gap-2">
      <Checkbox
        id="block-overdue"
        :model-value="blockBorrowOnOverdue"
        :disabled="disabled"
        @update:model-value="
          emit('update:blockBorrowOnOverdue', Boolean($event))
        "
      />
      <Label for="block-overdue">
        Blokir peminjaman baru bila ada pinjaman terlambat
      </Label>
    </div>
    <div class="flex items-center gap-2">
      <Checkbox
        id="block-unpaid"
        :model-value="blockBorrowOnUnpaidFine"
        :disabled="disabled"
        @update:model-value="
          emit('update:blockBorrowOnUnpaidFine', Boolean($event))
        "
      />
      <Label for="block-unpaid">
        Blokir peminjaman baru bila ada denda belum lunas
      </Label>
    </div>
  </div>
</template>
