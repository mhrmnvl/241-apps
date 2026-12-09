<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  ACQUISITION_SOURCE_LABELS,
  COPY_CONDITION_LABELS,
} from '@/shared/labels'

defineProps<{
  disabled?: boolean
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="copyCode"
    label="Kode Eksemplar"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="condition"
    label="Kondisi Awal"
    required
  >
    <Select
      :model-value="value"
      :disabled="disabled"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="(label, key) in COPY_CONDITION_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="acquisitionSource"
    label="Sumber Perolehan"
    required
  >
    <Select
      :model-value="value"
      :disabled="disabled"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="(label, key) in ACQUISITION_SOURCE_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="acquiredAt"
    label="Tanggal Perolehan"
    always-float
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        :disabled="disabled"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="notes"
    label="Catatan"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>
</template>
