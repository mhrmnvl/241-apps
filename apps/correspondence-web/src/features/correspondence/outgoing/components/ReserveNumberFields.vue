<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { LetterCategoryWithSequence } from '@/features/correspondence/templates/types'

defineProps<{
  activeCategories: LetterCategoryWithSequence[]
  letterDate: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:categoryId': [value: string]
  'update:letterDate': [value: string]
}>()

function handleCategoryChange(value: AcceptableValue): void {
  if (typeof value === 'string') {
    emit('update:categoryId', value)
  }
}
</script>

<template>
  <FloatingField
    v-slot="{ value }"
    name="categoryId"
    label="Kategori Surat"
    always-float
    required
  >
    <Select
      :model-value="value"
      :disabled="disabled"
      @update:model-value="handleCategoryChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih kategori" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="cat in activeCategories"
          :key="cat.id"
          :value="cat.id"
        >
          {{ cat.code }} — {{ cat.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <div class="grid gap-3 sm:grid-cols-2">
    <FloatingLabelField
      label="Tanggal Surat"
      required
      floating
    >
      <DatePicker
        :model-value="letterDate"
        allow-future-dates
        :disabled="disabled"
        @update:model-value="emit('update:letterDate', $event)"
      />
    </FloatingLabelField>

    <FloatingField
      v-slot="{ componentField }"
      name="city"
      label="Kota"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="subject"
    label="Perihal (Opsional)"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="recipientSummary"
    label="Ringkasan Tujuan (Opsional)"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="notes"
    label="Catatan (Opsional)"
    always-float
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
