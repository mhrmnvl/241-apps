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
import {
  CATEGORY_DIRECTION_LABELS,
  CATEGORY_SCOPE_LABELS,
} from '../../shared/config'

defineProps<{
  filteredAccountOptions: ComboboxOption[]
  submitting?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="code"
    label="Kode Kategori"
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
    label="Nama Kategori"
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
    name="direction"
    label="Arah Arus Kas"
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
        <SelectItem value="INFLOW">
          {{ CATEGORY_DIRECTION_LABELS.INFLOW }}
        </SelectItem>
        <SelectItem value="OUTFLOW">
          {{ CATEGORY_DIRECTION_LABELS.OUTFLOW }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="scope"
    label="Cakupan"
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
        <SelectItem value="GENERAL">
          {{ CATEGORY_SCOPE_LABELS.GENERAL }}
        </SelectItem>
        <SelectItem value="INTERNAL">
          {{ CATEGORY_SCOPE_LABELS.INTERNAL }}
        </SelectItem>
        <SelectItem value="EXTERNAL">
          {{ CATEGORY_SCOPE_LABELS.EXTERNAL }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="coaAccountId"
    label="Akun COA"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="filteredAccountOptions"
        :disabled="submitting"
        placeholder="Pilih akun COA"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>
</template>
