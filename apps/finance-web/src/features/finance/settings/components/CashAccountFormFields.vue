<script setup lang="ts">
import { AppCombobox, type ComboboxOption } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { CASH_ACCOUNT_TYPE_LABELS } from '../../shared/config'

defineProps<{
  isEditing: boolean
  availableCashCoaOptions: ComboboxOption[]
  submitting?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="code"
    label="Kode Akun Kas"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="code"
        :disabled="submitting"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="name"
    label="Nama Akun Kas / Bank"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="name"
        :disabled="submitting"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="type"
    label="Jenis"
    required
  >
    <Select
      :model-value="value"
      :disabled="submitting"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="CASH">
          {{ CASH_ACCOUNT_TYPE_LABELS.CASH }}
        </SelectItem>
        <SelectItem value="BANK">
          {{ CASH_ACCOUNT_TYPE_LABELS.BANK }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-if="!isEditing"
    v-slot="{ value, handleChange }"
    name="coaAccountId"
    label="Akun COA"
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="availableCashCoaOptions"
        :disabled="submitting"
        placeholder="Buat otomatis akun baru"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>
</template>
